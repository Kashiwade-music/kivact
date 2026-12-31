//! Role: The select recipe states, recipe table and default looks.
use crate::look_common::{description, mark, trigger};
use crate::theme::Look;

use crate::control_size::ControlSize;
use crate::recipe::recipe_table;
use kivact_core::custom::PartState;
use kivact_core::style::{Align, FlexDirection, Style, Theme, style};
use kivact_core::view::{OverlayAlign, Placement, SurfacePlacement, Variant};
use kivact_interaction::{ListItemState, PopupState};
use kivact_macros::Prop;

/// A select's trigger: a bordered field, its text muted while it shows
/// the placeholder.
pub(crate) fn select_trigger(t: &Theme, state: &Look<SelectTriggerState>) -> Style {
    let s = trigger(t).height(crate::look_common::height(t, state.size));
    if state.placeholder {
        s.color(kivact_core::style::color::TEXT_MUTED)
    } else {
        s
    }
}

/// The box of the trigger's text, which takes the room beside the chevron.
pub(crate) fn select_value(_: &Theme, _: &Look<PopupState>) -> Style {
    style().flex_grow(1).min_width(0)
}

pub(crate) fn option(t: &Theme, _: &Look<ListItemState>) -> Style {
    style()
        .padding_x(t.get(&kivact_core::style::space::MD_VAR))
        .height(t.get(&kivact_core::style::control::HEIGHT_VAR))
        .justify_content(kivact_core::style::Justify::Center)
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(t.get(&kivact_core::style::space::MD_VAR))
        .focus(style().background(kivact_core::style::color::HOVER))
        .selected(style().background(kivact_core::style::color::HOVER))
}

/// The box of the selected option's check, at the row's end.
pub(crate) fn option_check(_: &Theme, _: &Look<ListItemState>) -> Style {
    mark().width(16)
}

pub(crate) fn option_description(t: &Theme, _: &Look<ListItemState>) -> Style {
    description(t)
}

/// The floating list, whatever its place.
fn select_surface(t: &Theme, _: &Look<SelectSurfaceState>) -> Style {
    crate::look_common::surface_style(t)
}

/// A heading over the options of its group.
pub(crate) fn group_label(t: &Theme, _: &Look<PartState>) -> Style {
    style()
        .padding_x(t.get(&kivact_core::style::space::MD_VAR))
        .padding_y(t.get(&kivact_core::style::space::SM_VAR))
        .font_size(t.get(&kivact_core::style::font::SIZE_SMALL_VAR))
        .color(kivact_core::style::color::TEXT_MUTED)
}

/// The line between two groups.
pub(crate) fn separator(_: &Theme, _: &Look<PartState>) -> Style {
    style()
        .height(1)
        .flex_shrink(0)
        .background(kivact_core::style::color::BORDER)
}

pub(crate) fn select_indicator(_: &Theme, _: &Look<PopupState>) -> Style {
    mark().color(kivact_core::style::color::TEXT_MUTED)
}

/// Recipe variant supplied to options mounted in a touch sheet, with the size
/// of their control.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Prop)]
pub struct SelectSheetOption(pub ControlSize);

impl Variant for SelectSheetOption {}

/// The state of a select's trigger for its recipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectTriggerState {
    /// The actual input state of the trigger.
    pub input: PartState,
    /// Whether the list is open.
    pub open: bool,
    /// Whether the trigger shows the placeholder: no option is selected
    /// (the selected key is `None` or not among the options).
    pub placeholder: bool,
    /// Whether the caller, or the field around the select, marks it invalid.
    pub invalid: bool,
    /// Whether the list has a search field: the trigger of a combobox with
    /// [`ComboboxLayout::Trigger`](crate::ComboboxLayout::Trigger).
    pub searchable: bool,
    /// The size the caller chose with `Select::size` (by default the
    /// size of the group around it).
    pub size: ControlSize,
}

/// The state of a select's floating list for its recipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectSurfaceState {
    /// Whether the list is open.
    pub open: bool,
    /// Whether it lies over the trigger with the chosen option on the
    /// trigger's text, instead of beside the trigger.
    pub item_aligned: bool,
    /// The side of the trigger the list was asked to open on.
    pub side: Placement,
}

/// The state of an arrow at an end of a select's list for its recipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScrollArrowState {
    /// The end of the list it stands at: the top or the bottom.
    pub edge: kivact_core::geometry::Edge,
}

/// An arrow over the row at its end of the list.
fn scroll_arrow(_: &Theme, s: &Look<ScrollArrowState>) -> Style {
    let arrow = style()
        .position(kivact_core::style::Position::Absolute)
        .left(0)
        .right(0)
        .align_items(Align::Center)
        .padding_y(4)
        .background(kivact_core::style::color::SURFACE);
    if s.edge == kivact_core::geometry::Edge::Top {
        arrow.top(0)
    } else {
        arrow.bottom(0)
    }
}

recipe_table! {
    /// The recipes of a [`select`](super::select).
    SelectTheme {
        /// The trigger, which knows whether it shows the placeholder. Its
        /// [`indicator`](Self::indicator_recipe) holds the theme's `chevron-down`
        /// icon.
        trigger(trigger_recipe): SelectTriggerState = select_trigger,
        /// The box of the trigger's text (or of the caller's
        /// [`value`](super::Select::value)).
        value(value_recipe): PopupState = select_value,
        /// The floating list.
        surface(surface_recipe): SelectSurfaceState = select_surface,
        /// The heading over a group of options.
        group_label(group_label_recipe): PartState = group_label,
        /// The line between two groups.
        separator(separator_recipe): PartState = separator,
        /// An option row: its icon, its label and its description.
        option(option_recipe): ListItemState = option,
        /// The trailing box of an option, holding the theme's `check` icon
        /// while the option is selected. Every option has the box, so the
        /// labels line up; a custom [`Select::item`](super::Select::item)
        /// row shows no check.
        check(check_recipe): ListItemState = option_check,
        /// The box of the trigger's `chevron-down` icon.
        indicator(indicator_recipe): PopupState = select_indicator,
        /// The secondary line of an option with a description.
        description(description_recipe): ListItemState = option_description,
        /// An arrow at an end of the list (see
        /// [`scroll_arrows`](Self::scroll_arrows)), holding the theme's
        /// `chevron-up` or `chevron-down` icon.
        scroll_arrow(scroll_arrow_recipe): ScrollArrowState = scroll_arrow,
    }
    settings {
        /// Where the list opens, as far as the caller's `placement` leaves it
        /// open.
        placement(placement_value): SurfacePlacement =
            Placement::Below.align(OverlayAlign::Center).offset(4.0),
        /// Whether arrows at the ends of a long list scroll it while the
        /// pointer rests on them, in place of its scrollbar.
        scroll_arrows(scroll_arrows_value): bool = false,
        /// Whether a select without a `placement` opens its list over the
        /// trigger, with the chosen option on the trigger's text.
        item_aligned(item_aligned_value): bool = false,
    }
}
