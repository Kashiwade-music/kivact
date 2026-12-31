//! Role: The default recipes of the sidebar's menus: rows, actions, badges and sub lists.

use super::state::{
    SidebarActionState, SidebarChevron, SidebarItemState, SidebarMenuButtonState,
    SidebarMenuButtonVariant, SidebarState, between,
};
use super::vars;
use crate::ControlSize;
use crate::recipe::Look;
use kivact_core::motion::{Easing, Transition};
use kivact_core::style::{
    Align, Color, FlexDirection, Justify, Overflow, Position, Style, Theme, TransitionProp,
    control, font, pct, style,
};

/// The fill and the text of a row that is hovered, pressed, active or open.
fn lit() -> Style {
    style()
        .background(vars::ACCENT)
        .color(vars::ACCENT_FOREGROUND)
}

/// The height of a row of `size`.
fn row_height(size: ControlSize) -> f64 {
    match size {
        ControlSize::ExtraSmall => 24.0,
        ControlSize::Small => 28.0,
        ControlSize::Medium => 32.0,
        ControlSize::Large => 48.0,
    }
}

/// The top of a 20 px badge or action beside the first line of a row of `size`.
fn row_corner(size: ControlSize) -> f64 {
    match size {
        ControlSize::ExtraSmall => 2.0,
        ControlSize::Small => 4.0,
        ControlSize::Medium => 6.0,
        ControlSize::Large => 10.0,
    }
}

/// A row of items centered along its height.
fn centered_row() -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
}

/// `s` faded by the theme while `off`.
fn disabled(theme: &Theme, s: Style, off: bool) -> Style {
    if off {
        s.opacity(theme.get(&control::DISABLED_OPACITY_VAR))
    } else {
        s
    }
}

/// A 16 px chevron that points to the end while shut and down while open.
pub(super) fn chevron(open: bool, rtl: bool) -> Style {
    let turn = match (open, rtl) {
        (true, _) => 90.0,
        (false, true) => 180.0,
        (false, false) => 0.0,
    };
    centered_row()
        .justify_content(Justify::Center)
        .flex_shrink(0)
        .size(16, 16)
        .rotate(turn)
        .transition(
            TransitionProp::Transform,
            Transition::tween(200.0, Easing::Ease),
        )
}

/// A menu: a full-width column.
pub(super) fn menu(_theme: &Theme, _state: &Look<SidebarState>) -> Style {
    style().width(pct(100)).min_width(0)
}

/// The box of a menu row: what its action and its toggle are placed in, and
/// what shows them while it is hovered.
pub(super) fn menu_item(_theme: &Theme, _state: &Look<SidebarItemState>) -> Style {
    style()
        .group()
        .position(Position::Relative)
        .flex_direction(FlexDirection::Column)
        .width(pct(100))
        .min_width(0)
}

/// The button of a menu row: the row's height and colors, lit while it is
/// active, hovered, pressed or its menu is open. It narrows to its icon with
/// the panel.
pub(super) fn menu_button(theme: &Theme, state: &Look<SidebarMenuButtonState>) -> Style {
    let (item, share) = (state.item, state.text_share);
    let gap = theme.get(&vars::SPACING_VAR);
    let padding = if item.size == ControlSize::Large {
        gap * share
    } else {
        gap
    };
    let s = centered_row()
        .group()
        .flex_direction(if item.rtl {
            FlexDirection::RowReverse
        } else {
            FlexDirection::Row
        })
        .gap(gap)
        .width(pct(100))
        .flex_shrink(0)
        .height(between(32.0, row_height(item.size), share))
        .padding(padding)
        .overflow(Overflow::Hidden)
        .border_radius(vars::ITEM_RADIUS)
        .font_size(theme.get(&font::SIZE_SMALL_VAR))
        .font_weight(if item.active { 500 } else { 400 })
        .color(vars::FOREGROUND);
    let s =
        if state.variant::<SidebarMenuButtonVariant>() == Some(SidebarMenuButtonVariant::Outline) {
            s.background(vars::PAGE)
                .outline(1, vars::BORDER)
                .hover(lit().outline(1, vars::ACCENT))
        } else {
            s.background(Color::TRANSPARENT).hover(lit())
        };
    let s = if item.active || item.menu_open {
        s.merge(&lit())
    } else {
        s
    };
    let s = s
        .active(lit())
        .focus_visible(style().outline(2, vars::RING));
    let s = disabled(theme, s, item.disabled);
    let s = if share == 0.0 { s.width(32) } else { s };
    if item.actions == 0 || item.is_icon_only() {
        return s;
    }
    let room = gap + 24.0 * item.actions as f64;
    if item.rtl {
        s.padding_left(room)
    } else {
        s.padding_right(room)
    }
}

/// The label of a menu row, over its description: it fills the row.
pub(super) fn menu_button_label(_theme: &Theme, state: &Look<SidebarItemState>) -> Style {
    style()
        .flex_direction(FlexDirection::Column)
        .align_items(if state.rtl { Align::End } else { Align::Start })
        .flex_grow(1)
        .flex_basis(0)
        .min_width(0)
}

/// The label of a row with two lines: one step larger, in a medium weight.
pub(super) fn menu_button_title(theme: &Theme, _state: &Look<SidebarItemState>) -> Style {
    style()
        .font_size(theme.get(&font::SIZE_SMALL_VAR) + 2.0)
        .font_weight(500)
        .line_height(1.25)
}

/// The second line of a row.
pub(super) fn menu_button_description(theme: &Theme, _state: &Look<SidebarItemState>) -> Style {
    style()
        .font_size(theme.get(&font::SIZE_SMALL_VAR))
        .font_weight(400)
}

/// The view at the end of a menu row, before its badge: a centered row.
pub(super) fn menu_button_end(_theme: &Theme, _state: &Look<SidebarItemState>) -> Style {
    centered_row().flex_shrink(0)
}

/// The chevron of a menu row with a sub list.
pub(super) fn menu_button_chevron(_theme: &Theme, state: &Look<SidebarItemState>) -> Style {
    chevron(state.expanded == Some(true), state.rtl)
}

/// The count at the end of a menu row: a 20 px box of tabular figures.
pub(super) fn menu_badge(theme: &Theme, state: &Look<SidebarItemState>) -> Style {
    let s = centered_row()
        .position(Position::Absolute)
        .top(row_corner(state.size))
        .height(20)
        .min_width(20)
        .padding_x(4)
        .justify_content(Justify::Center)
        .font_size(theme.get(&font::SIZE_SMALL_VAR))
        .font_weight(500)
        .tabular_nums()
        .color(if state.active {
            vars::ACCENT_FOREGROUND
        } else {
            vars::FOREGROUND
        })
        .group_hover(style().color(vars::ACCENT_FOREGROUND));
    at_end(s, state.rtl, 4.0)
}

/// `s` with its end edge `px` inside the row's.
fn at_end(s: Style, rtl: bool, px: f64) -> Style {
    if rtl { s.left(px) } else { s.right(px) }
}

/// The place of a 20 px control beside a row's button.
fn control_place(state: &SidebarItemState) -> Style {
    centered_row()
        .position(Position::Absolute)
        .top(row_corner(state.size))
        .size(20, 20)
        .justify_content(Justify::Center)
}

/// The place of the action at the end of a menu row.
pub(super) fn menu_action(_theme: &Theme, state: &Look<SidebarItemState>) -> Style {
    at_end(control_place(state), state.rtl, 4.0)
}

/// The place of a chevron that is a button: over the row's icon, or at the
/// end, before the row's action.
pub(super) fn menu_toggle(_theme: &Theme, state: &Look<SidebarItemState>) -> Style {
    let s = control_place(state);
    if state.chevron == SidebarChevron::Icon {
        return at_end(s, !state.rtl, 8.0);
    }
    let after = state.actions.saturating_sub(1) as f64;
    at_end(s, state.rtl, 4.0 + 24.0 * after)
}

/// A small icon button: a 20 px square, lit while it is hovered. One that
/// waits for its row is transparent until the row is hovered or focused, or
/// what it opens is open.
pub(super) fn action(_theme: &Theme, state: &Look<SidebarActionState>) -> Style {
    let s = centered_row()
        .size(20, 20)
        .flex_shrink(0)
        .justify_content(Justify::Center)
        .border_radius(vars::ITEM_RADIUS)
        .color(vars::FOREGROUND)
        .hover(lit())
        .focus_visible(style().outline(2, vars::RING));
    if state.on_hover && !state.expanded {
        let shown = style().opacity(1.0);
        s.opacity(0.0).group_hover(shown.clone()).group_focus(shown)
    } else {
        s
    }
}

/// The sub list under a menu row: indented behind a rule.
pub(super) fn menu_sub(_theme: &Theme, state: &Look<SidebarItemState>) -> Style {
    let s = style()
        .flex_direction(FlexDirection::Column)
        .gap(4)
        .min_width(0)
        .margin_x(14)
        .padding_x(10)
        .padding_y(2);
    if state.rtl {
        s.translate_x(-1).border_right(1, vars::BORDER)
    } else {
        s.translate_x(1).border_left(1, vars::BORDER)
    }
}

/// A link in a sub list: 28 px high, lit while it is the current page.
pub(super) fn sub_button(theme: &Theme, state: &Look<SidebarItemState>) -> Style {
    let gap = theme.get(&vars::SPACING_VAR);
    let s = centered_row()
        .gap(gap)
        .height(28)
        .min_width(0)
        .translate_x(if state.rtl { 1 } else { -1 })
        .padding_x(gap)
        .overflow(Overflow::Hidden)
        .border_radius(vars::ITEM_RADIUS)
        .font_size(theme.get(&font::SIZE_SMALL_VAR))
        .color(vars::FOREGROUND)
        .background(Color::TRANSPARENT)
        .hover(lit())
        .active(lit())
        .focus_visible(style().outline(2, vars::RING));
    let s = if state.active { s.merge(&lit()) } else { s };
    disabled(theme, s, state.disabled)
}
