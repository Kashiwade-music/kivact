//! Role: The avatar component: an image or initials with a fallback.

use super::look::AvatarShape;
use crate::ControlSize;
use crate::avatar::initials::initials as initials_of;
use crate::avatar::look::AvatarTheme;
use crate::control_size::default_control_size;
use crate::layer::{with_base_recipe_style, with_recipe_style};
use crate::theme::AvatarState;
use kivact_core::custom::Caller;
use kivact_core::state::{IntoValue, Value};
use kivact_core::style::{Align, Justify, Position, pct, style};
use kivact_core::view::{
    Asset, ImageFit, ImageStatus, IntoView, Role, Variants, View, ViewFn, dynamic, node, node_ref,
    text,
};
use kivact_interaction::Tone;
use kivact_macros::component;

/// A person's picture `src`, or their initials while there is no picture.
///
/// `name` is the accessible name and gives the initials; `initials` sets
/// other letters. `fallback_src` is a second picture for when the first is
/// missing or broken, and `fallback_content` a view in place of the letters.
/// `status` puts a mark in the color of a tone at the corner, `status_icon`
/// an icon in that mark, and `status_content` any other view there.
/// `name_tooltip` decides whether the name shows in a tooltip; without it
/// the theme decides.
#[component]
pub fn avatar(
    name: Value<String>,
    #[prop(default = None::<Asset>)] src: Value<Option<Asset>>,
    #[prop(default = None::<Asset>)] fallback_src: Value<Option<Asset>>,
    initials: Option<Value<String>>,
    fallback_content: Option<ViewFn>,
    size: Option<Value<ControlSize>>,
    #[prop(default = AvatarShape::Circle)] shape: Value<AvatarShape>,
    #[prop(default = None::<Tone>)] status: Value<Option<Tone>>,
    status_icon: Option<View>,
    status_content: Option<View>,
    name_tooltip: Option<Value<bool>>,
    #[caller] caller: Caller,
) -> impl Element {
    let variants = caller.variants();
    let size = size.unwrap_or_else(default_control_size);
    let mut root = node().role(Role::Image);
    if caller.has_press() {
        root = root.part(kivact_interaction::use_button().control());
    }
    let accessible_name = caller.name().unwrap_or(name);
    let label = accessible_label(accessible_name, status);
    let letters = Letters {
        text: initials.unwrap_or_else(|| (move || initials_of(&name.get())).into_value()),
        content: fallback_content,
    };
    let content = dynamic(
        move || (src.get(), fallback_src.get()),
        move |(asset, fallback)| match (asset, fallback) {
            (Some(asset), fallback) => picture(asset, fallback, letters.clone()),
            (None, Some(asset)) => picture(asset, None, letters.clone()),
            (None, None) => letters.view(),
        },
    );
    let state = move || AvatarState {
        size: size.get(),
        shape: shape.get(),
        status: status.get(),
    };
    let image = with_recipe_style(
        node().child(content),
        |r: &AvatarTheme| r.image_recipe(),
        &variants,
        state,
    );
    let mark = status_mark(state, status, status_icon, &variants);
    let status_content = status_content.map(|content| {
        with_recipe_style(
            node().child(content),
            |r: &AvatarTheme| r.status_content_recipe(),
            &variants,
            state,
        )
    });
    let root = with_base_recipe_style(
        root.name(label),
        |r: &AvatarTheme| r.root_recipe(),
        &variants,
        state,
    )
    .base_style(style().position(Position::Relative))
    .child(image)
    .child(status_content)
    .child(mark);
    // The theme's setting is the default; a caller's `name_tooltip` wins.
    let enabled = name_tooltip.unwrap_or_else(|| {
        let theme_default = *kivact_core::style::use_theme()
            .get()
            .ext::<AvatarTheme>()
            .name_tooltip_value();
        theme_default.into_value()
    });
    crate::tooltip(name, root).enabled(enabled)
}

/// What an avatar without a picture shows: letters, or the caller's view.
#[derive(Clone)]
struct Letters {
    text: Value<String>,
    content: Option<ViewFn>,
}

impl Letters {
    fn view(&self) -> View {
        match &self.content {
            Some(content) => content.call(()),
            None => text(self.text).into_view(),
        }
    }
}

fn picture(asset: Asset, fallback: Option<Asset>, letters: Letters) -> View {
    let reference = node_ref();
    let status = reference.image_status();
    let photo = kivact_core::view::image(asset)
        .node_ref(reference)
        .on_image_error(|_| ())
        .fit(ImageFit::Cover)
        .style(
            style()
                .position(Position::Absolute)
                .left(0)
                .top(0)
                .size(pct(100), pct(100)),
        );
    node()
        .style(
            style()
                .size(pct(100), pct(100))
                .align_items(Align::Center)
                .justify_content(Justify::Center),
        )
        .child(photo)
        .child(kivact_core::view::show(
            move || status.get() != ImageStatus::Ready,
            move || match fallback.clone() {
                Some(asset) => picture(asset, None, letters.clone()),
                None => letters.view(),
            },
        ))
        .into_view()
}

/// The name, followed by the status in words while there is one.
fn accessible_label(name: Value<String>, status: Value<Option<Tone>>) -> Value<String> {
    let neutral = kivact_core::i18n::message("avatar.status.neutral", "Neutral");
    let info = kivact_core::i18n::message("avatar.status.info", "Information");
    let success = kivact_core::i18n::message("avatar.status.success", "Available");
    let warning = kivact_core::i18n::message("avatar.status.warning", "Away");
    let danger = kivact_core::i18n::message("avatar.status.danger", "Busy");
    let accent = kivact_core::i18n::message("avatar.status.accent", "Active");
    (move || {
        let Some(tone) = status.get() else {
            return name.get();
        };
        let status = match tone {
            Tone::Neutral => neutral,
            Tone::Info => info,
            Tone::Success => success,
            Tone::Warning => warning,
            Tone::Danger => danger,
            Tone::Accent => accent,
        };
        format!("{}, {}", name.get(), status.get())
    })
    .into_value()
}

/// The mark at the corner: there while the avatar has a status, and always
/// when it holds an icon.
fn status_mark(
    state: impl Fn() -> AvatarState + Copy + 'static,
    status: Value<Option<Tone>>,
    icon: Option<View>,
    variants: &Variants,
) -> View {
    let mark = move |variants: &Variants| {
        with_base_recipe_style(node(), |r: &AvatarTheme| r.status_recipe(), variants, state)
    };
    if let Some(icon) = icon {
        let icon = with_recipe_style(
            node().child(icon),
            |r: &AvatarTheme| r.status_icon_recipe(),
            variants,
            state,
        );
        return mark(variants).child(icon).into_view();
    }
    let variants = variants.clone();
    kivact_core::view::show(move || status.get().is_some(), move || mark(&variants)).into_view()
}
