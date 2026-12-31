//! Role: The badge component: a short status label.

use crate::badge::look::BadgeTheme;
use crate::layer::{with_base_recipe_style, with_recipe_style};
use crate::theme::BadgeState;
use kivact_core::custom::Caller;
use kivact_core::state::Value;
use kivact_core::view::{View, node, row, text};
use kivact_interaction::Tone;
use kivact_macros::component;

/// A short status label. `icon` goes before the label and `end` after
/// it; the theme sets their size. A badge with an `on_press` handler takes
/// the focus and is pressed like a button.
#[component]
pub fn badge(
    label: Value<String>,
    #[prop(default = Tone::Neutral)] tone: Value<Tone>,
    icon: Option<View>,
    end: Option<View>,
    #[caller] caller: Caller,
) -> impl Element {
    let variants = caller.variants();
    let actionable = caller.has_press();
    let invalid = caller.invalid();
    let has_icon = icon.is_some();
    let has_end = end.is_some();
    let part = kivact_core::custom::part(move |input| BadgeState {
        tone: tone.get(),
        input,
        actionable,
        has_icon,
        has_end,
        invalid: invalid.is_some_and(|invalid| invalid.get()),
    });
    let state = part.state();
    let icon_variants = variants.clone();
    let icon_box = move |icon: View| {
        with_recipe_style(
            node().child(icon),
            |r: &BadgeTheme| r.icon_recipe(),
            &icon_variants,
            move || state.get(),
        )
    };
    let mut root = row(()).name(label).part(part);
    if actionable {
        root = root.part(kivact_interaction::use_button().control());
    }
    with_base_recipe_style(
        root,
        |r: &BadgeTheme| r.root_recipe(),
        &variants,
        move || state.get(),
    )
    .child(icon.map(&icon_box))
    .child(with_recipe_style(
        text(label),
        |r: &BadgeTheme| r.label_recipe(),
        &variants,
        move || state.get(),
    ))
    .child(end.map(&icon_box))
}
