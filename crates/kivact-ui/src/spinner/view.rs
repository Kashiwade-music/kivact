//! Role: The spinner component: an animated busy indicator.

use crate::ControlSize;
use crate::control_size::default_control_size;
use crate::layer::with_recipe_style;
use crate::spinner::look::SpinnerTheme;
use crate::theme::SpinnerState;
use kivact_core::custom::Caller;
use kivact_core::motion::{Animated, Easing, Repeat, Transition};
use kivact_core::state::Value;
use kivact_core::view::{Element, Role, View, node};
use kivact_macros::component;

/// A small turning glyph announced as loading, with an optional label under
/// it. In a box smaller than the glyph, such as the icon of a badge, it
/// shrinks to fit.
#[component]
pub fn spinner(
    size: Option<Value<ControlSize>>,
    label_content: Option<View>,
    #[caller] caller: Caller,
) -> impl Element {
    let variants = caller.variants();
    let size = size.unwrap_or_else(default_control_size);
    let theme = kivact_core::style::use_theme().get();
    let period_ms = theme.get(&crate::spinner::look::PERIOD_MS_VAR);
    let recipes = theme.ext::<SpinnerTheme>();
    let reduced_period = *recipes.reduced_period_value();
    let icon = recipes.glyph_value().clone();
    let glyph = kivact_core::view::dynamic(
        move || {
            let reduced = kivact_core::platform::is_motion_reduced().get();
            let essential = reduced && reduced_period.is_some();
            let period = if reduced {
                reduced_period.unwrap_or(period_ms)
            } else {
                period_ms
            };
            (period, essential)
        },
        move |(period, essential)| {
            let transition = Transition::tween(period, Easing::Linear).repeat(Repeat::Forever);
            let transition = if essential {
                transition.essential()
            } else {
                transition
            };
            let turn = Animated::from(0.0, 360.0, transition);
            let state = move || SpinnerState {
                size: size.get(),
                turn: turn.get(),
            };
            let glyph = match icon.clone() {
                Some(icon) => kivact_core::view::icon(icon),
                None => node(),
            };
            // Over the size an icon has by itself.
            with_recipe_style(glyph, |r: &SpinnerTheme| r.root_recipe(), &variants, state)
        },
    );
    node()
        .role(Role::Status)
        .name(kivact_core::i18n::message("spinner.loading", "Loading"))
        .with_node(|node| {
            node.base_style(move || {
                kivact_core::style::style()
                    .flex_direction(kivact_core::style::FlexDirection::Column)
                    .align_items(kivact_core::style::Align::Center)
                    .gap(crate::spinner::look::GAP)
                    .max_width(kivact_core::style::pct(100))
                    .max_height(kivact_core::style::pct(100))
                    .flex_shrink(0)
            })
        })
        .child(glyph)
        .child(label_content)
}
