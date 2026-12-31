//! Role: The button group recipe state, recipe table and default looks.

use crate::control_size::ControlSize;
use crate::recipe::{Look, recipe_table};
use kivact_core::style::{
    Align, Color, FlexDirection, Length, Style, Theme, ThemeVar, auto, space, style,
};
use kivact_core::view::Orientation;

/// The gap between the buttons of a group.
pub static GAP_VAR: ThemeVar<f64> = ThemeVar::new("button_group.gap", 0.0);
/// [`GAP_VAR`] as a length for a style.
pub const GAP: Length = Length::var(&GAP_VAR);
/// The corner radius of a group, and of its joined edges.
pub static RADIUS_VAR: ThemeVar<f64> = ThemeVar::new("button_group.radius", 0.0);
/// [`RADIUS_VAR`] as a length for a style.
pub const RADIUS: Length = Length::var(&RADIUS_VAR);
/// The divider between the buttons of a group.
pub static DIVIDER_VAR: ThemeVar<Color> = ThemeVar::new("button_group.divider", Color::TRANSPARENT);
/// The divider between the buttons of a solid group.
pub static SOLID_DIVIDER_VAR: ThemeVar<Color> =
    ThemeVar::new("button_group.solid_divider", Color::TRANSPARENT);
/// The background of a group's text cell.
pub static TEXT_BACKGROUND_VAR: ThemeVar<Color> =
    ThemeVar::new("button_group.text_background", Color::TRANSPARENT);
/// The text color of a group's text cell.
pub static TEXT_COLOR_VAR: ThemeVar<Color> = ThemeVar::new("button_group.text_color", Color::BLACK);

pub(crate) fn button_root(_: &Theme, look: &Look<ButtonGroupState>) -> Style {
    style()
        .flex_direction(if look.orientation == Orientation::Vertical {
            FlexDirection::Column
        } else if look.rtl {
            FlexDirection::RowReverse
        } else {
            FlexDirection::Row
        })
        .align_items(Align::Stretch)
        .gap(if look.nested { space::SM } else { GAP })
        .border_radius(RADIUS)
}

pub(crate) fn button_separator(theme: &Theme, look: &Look<ButtonGroupState>) -> Style {
    let base = style()
        .flex_shrink(0)
        .align_self(Align::Stretch)
        .background(theme.get(&DIVIDER_VAR));
    if look.orientation == Orientation::Vertical {
        base.height(1).margin_x(1)
    } else {
        base.width(1).margin_y(1)
    }
}

pub(crate) fn button_text(theme: &Theme, _: &Look<ButtonGroupState>) -> Style {
    style()
        .align_items(Align::Center)
        .gap(8)
        .padding_x(10)
        .border(1, theme.get(&DIVIDER_VAR))
        .background(theme.get(&TEXT_BACKGROUND_VAR))
        .color(theme.get(&TEXT_COLOR_VAR))
        .font_size(12)
        .font_weight(500)
        .text_wrap(false)
}

/// A control in the group: only the outer corners of the group are round, and
/// a control after the first has the divider as the edge it shares.
pub(crate) fn button_control(theme: &Theme, look: &Look<ButtonGroupMemberState>) -> Style {
    let divider = theme.get(if look.kind == ButtonGroupMemberKind::Solid {
        &SOLID_DIVIDER_VAR
    } else {
        &DIVIDER_VAR
    });
    let radius = theme.get(&RADIUS_VAR);
    let first = if look.first { radius } else { 0.0 };
    let last = if look.last { radius } else { 0.0 };
    let vertical = look.layout.orientation == Orientation::Vertical;
    let (tl, tr, br, bl) = if vertical {
        (first, first, last, last)
    } else if look.layout.rtl {
        (last, first, first, last)
    } else {
        (first, last, last, first)
    };
    let base = style()
        .active(style().scale(1))
        .border_radius_corners(tl, tr, br, bl);
    let base = if look.kind == ButtonGroupMemberKind::Field && !vertical {
        base.width(auto()).flex_grow(1).min_width(0)
    } else {
        base
    };
    if look.first {
        base
    } else if vertical {
        base.border_top(1, divider)
    } else if look.layout.rtl {
        base.border_right(1, divider)
    } else {
        base.border_left(1, divider)
    }
}

/// Layout supplied to group and auxiliary cell recipes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonGroupState {
    pub orientation: Orientation,
    pub size: ControlSize,
    pub rtl: bool,
    /// Whether the children are button groups themselves: such a group spaces
    /// them instead of joining them.
    pub nested: bool,
}

/// Position of a child within a joined group, derived from the child list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonGroupMemberState {
    pub layout: ButtonGroupState,
    pub first: bool,
    pub last: bool,
    pub kind: ButtonGroupMemberKind,
}

/// What a control of a button group is, as far as the group treats it
/// differently.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonGroupMemberKind {
    /// As wide as its content.
    #[default]
    Plain,
    /// Filled with the accent or the danger color, on which the ordinary
    /// divider does not show.
    Solid,
    /// A field, which takes the width the other controls of a row leave.
    Field,
}

recipe_table! {
    /// Joined action group surface and auxiliary cell recipes.
    ButtonGroupTheme {
        /// The row or column of the children.
        root(root_recipe): ButtonGroupState = button_root,
        /// What the group changes in the look of a control in it (a button, a
        /// text input, an input group, a select's trigger, a text cell), over
        /// the control's own recipe: the corners and the edge it shares with
        /// the control before it.
        control(control_recipe): ButtonGroupMemberState = button_control,
        separator(separator_recipe): ButtonGroupState = button_separator,
        text(text_recipe): ButtonGroupState = button_text,
    }
}
