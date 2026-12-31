//! Role: The disclosure recipe state, recipe table and default looks.

use crate::recipe::recipe_table;
use crate::theme::Look;
use kivact_core::motion::Transition;
use kivact_core::style::{Align, FlexDirection, Justify, Style, Theme, style};
use std::time::Duration;

/// Timing of a disclosure's opening and closing. Configure it through [`DisclosureTheme`].
#[derive(Clone, Debug, PartialEq)]
pub struct DisclosureMotion {
    /// Whether the content of a disclosure animates its size. A code block
    /// that folds under its title always does, with the same transition.
    pub animate: bool,
    /// The duration of the size animation.
    pub duration: Duration,
    /// The transition of the size animation; `None` uses a tween of `duration`.
    pub transition: Option<Transition>,
}

impl Default for DisclosureMotion {
    fn default() -> Self {
        Self {
            animate: false,
            duration: Duration::from_millis(200),
            transition: None,
        }
    }
}

/// A disclosure: the trigger over the content.
pub(crate) fn disclosure_root(_: &Theme, _: &Look<DisclosureRecipeState>) -> Style {
    style().flex_direction(FlexDirection::Column)
}

/// A disclosure's trigger: the title at the start and the indicator at the end.
pub(crate) fn disclosure_trigger(t: &Theme, _: &Look<DisclosureRecipeState>) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .justify_content(Justify::SpaceBetween)
        .gap(t.get(&kivact_core::style::space::MD_VAR))
        .padding_y(t.get(&kivact_core::style::space::MD_VAR))
        .font_size(t.get(&kivact_core::style::font::SIZE_VAR))
        .font_weight(t.get(&kivact_core::style::font::WEIGHT_STRONG_VAR))
        .color(kivact_core::style::color::TEXT)
        .border_radius(t.get(&kivact_core::style::radius::MD_VAR))
        .hover(style().background(kivact_core::style::color::HOVER))
        .active(style().background(kivact_core::style::color::PRESSED))
}

/// The box of a disclosure's `chevron-down` icon, turned up while it is open.
pub(crate) fn disclosure_indicator(_: &Theme, state: &Look<DisclosureRecipeState>) -> Style {
    style()
        .size(16, 16)
        .flex_shrink(0)
        .color(kivact_core::style::color::TEXT_MUTED)
        .rotate(if state.open { 180 } else { 0 })
}

/// A disclosure's content under the trigger.
pub(crate) fn disclosure_content(t: &Theme, _: &Look<DisclosureRecipeState>) -> Style {
    style()
        .flex_direction(FlexDirection::Column)
        .padding_bottom(t.get(&kivact_core::style::space::MD_VAR))
        .color(kivact_core::style::color::TEXT_MUTED)
}

/// Where a section stands in its disclosure group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisclosureGroupPosition {
    /// The section's index, from 0.
    pub index: usize,
    /// How many sections the group has.
    pub count: usize,
}

/// What a disclosure's recipes read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisclosureRecipeState {
    /// The input state of the trigger or the content.
    pub input: kivact_core::custom::PartState,
    /// Whether the section is open.
    pub open: bool,
    /// Where the section stands in its group; `None` outside a group.
    pub group: Option<DisclosureGroupPosition>,
}

impl DisclosureRecipeState {
    pub(crate) fn from_part(
        state: kivact_interaction::DisclosureState,
        group: Option<DisclosureGroupPosition>,
    ) -> Self {
        Self {
            input: state.input,
            open: state.open,
            group,
        }
    }
}

recipe_table! {
    /// The recipes of a [`disclosure`](super::disclosure); all of them get
    /// the trigger's or the content's [`DisclosureRecipeState`].
    DisclosureTheme {
        /// The column of the trigger over the content.
        root(root_recipe): DisclosureRecipeState = disclosure_root,
        /// The trigger: the title and the indicator in a row.
        trigger(trigger_recipe): DisclosureRecipeState = disclosure_trigger,
        /// The box of the trigger's `chevron-down` icon, which a look turns
        /// while the content is open.
        indicator(indicator_recipe): DisclosureRecipeState = disclosure_indicator,
        /// The content under the trigger.
        content(content_recipe): DisclosureRecipeState = disclosure_content,
    }
    settings {
        /// The motion of the content's size; see [`DisclosureMotion`].
        motion(motion_value): DisclosureMotion = DisclosureMotion::default(),
    }
}
