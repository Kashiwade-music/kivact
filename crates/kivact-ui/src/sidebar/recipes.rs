//! Role: The default recipes of the sidebar's panel, groups and small parts.
//!
//! They read the theme's variables. While a sidebar opens or closes,
//! [`SidebarFrameState::openness`] moves between 0 and 1 and the sizes follow it.

use super::state::{
    SidebarCollapsible, SidebarFrameState, SidebarGroupLabelState, SidebarGroupState, SidebarPlace,
    SidebarSide, SidebarState, SidebarVariant, between,
};
use super::vars;
use crate::recipe::Look;
use kivact_core::style::{
    Align, Color, Cursor, FlexDirection, Justify, Overflow, Position, Shadow, Style, Theme, color,
    font, pct, style,
};

/// The width of the open panel.
fn open_width(theme: &Theme, state: &SidebarFrameState) -> f64 {
    state.width.unwrap_or_else(|| theme.get(&vars::WIDTH_VAR))
}

/// The room the panel takes beside the page.
fn room(theme: &Theme, state: &SidebarFrameState) -> f64 {
    let icon = theme.get(&vars::WIDTH_ICON_VAR);
    let closed = match state.panel.collapsible {
        SidebarCollapsible::Offcanvas => 0.0,
        SidebarCollapsible::Icon if state.panel.variant.is_framed() => icon + 16.0,
        SidebarCollapsible::Icon => icon,
        SidebarCollapsible::None => return open_width(theme, state),
    };
    between(closed, open_width(theme, state), state.openness)
}

/// The drop shadow of a floating panel and of an inset page.
fn card_shadow(s: Style) -> Style {
    s.shadow(Shadow::new(0, 1, 3, Color::BLACK.with_alpha(0.1)))
        .shadow(Shadow::new(0, 1, 2, Color::BLACK.with_alpha(0.1)).spread(-1))
}

/// The provider: a column that fills its parent. It clips a panel that is out of view.
pub(super) fn provider(_theme: &Theme, state: &Look<SidebarFrameState>) -> Style {
    let s = style()
        .width(pct(100))
        .height(pct(100))
        .min_width(0)
        .min_height(0)
        .flex_direction(FlexDirection::Column);
    let s = if state.panel.variant == SidebarVariant::Inset {
        s.background(vars::BACKGROUND)
    } else {
        s
    };
    if state.panel.collapsible == SidebarCollapsible::Offcanvas && state.openness < 1.0 {
        s.overflow(Overflow::Hidden)
    } else {
        s
    }
}

/// The room a sidebar takes; the panel slides in it.
pub(super) fn sidebar(theme: &Theme, state: &Look<SidebarFrameState>) -> Style {
    let s = style()
        .position(Position::Relative)
        .flex_direction(FlexDirection::Column)
        .flex_shrink(0)
        .height(pct(100))
        .min_height(0)
        .color(vars::FOREGROUND);
    match state.panel.place {
        SidebarPlace::Sheet => s.width(pct(100)),
        SidebarPlace::Docked => s.z_index(10).width(room(theme, state)),
        // Nothing slides in a plain column, so it is its own surface and the
        // author's background replaces this one.
        SidebarPlace::Fixed => s
            .z_index(10)
            .width(room(theme, state))
            .background(vars::BACKGROUND),
    }
}

/// The box that slides: it keeps its width while it leaves the view, and
/// narrows on the way to a column of icons.
pub(super) fn container(theme: &Theme, state: &Look<SidebarFrameState>) -> Style {
    let panel = state.panel;
    let s = style()
        .flex_direction(FlexDirection::Column)
        .height(pct(100));
    if panel.place != SidebarPlace::Docked {
        return s.width(pct(100));
    }
    let offcanvas = panel.collapsible == SidebarCollapsible::Offcanvas;
    let width = if offcanvas {
        open_width(theme, state)
    } else {
        // A framed column of icons is 2 px wider than its room, for its outline.
        let frame = if panel.variant.is_framed() { 2.0 } else { 0.0 };
        room(theme, state) + frame * (1.0 - state.openness)
    };
    let away = if offcanvas {
        -width * (1.0 - state.openness)
    } else {
        0.0
    };
    let s = s.position(Position::Absolute).top(0).width(width);
    let s = match panel.side {
        SidebarSide::Left => s.left(away),
        SidebarSide::Right => s.right(away),
    };
    match (panel.variant.is_framed(), panel.side) {
        (true, _) => s.padding(theme.get(&vars::SPACING_VAR)),
        (false, _) if !panel.bordered => s,
        (false, SidebarSide::Left) => s.border_right(1, vars::BORDER),
        (false, SidebarSide::Right) => s.border_left(1, vars::BORDER),
    }
}

/// The panel's surface.
pub(super) fn panel(theme: &Theme, state: &Look<SidebarState>) -> Style {
    let s = style()
        .flex_direction(FlexDirection::Column)
        .width(pct(100))
        .height(pct(100))
        .min_width(0)
        .color(vars::FOREGROUND)
        .font_size(theme.get(&font::SIZE_SMALL_VAR));
    let s = if state.place == SidebarPlace::Fixed {
        s
    } else {
        s.background(vars::BACKGROUND)
    };
    if state.place == SidebarPlace::Docked && state.variant == SidebarVariant::Floating {
        card_shadow(
            s.border_radius(vars::ITEM_RADIUS)
                .outline(1, vars::BORDER)
                .overflow(Overflow::Hidden),
        )
    } else {
        s
    }
}

/// The sheet of a narrow window, over the look of the theme's drawer.
pub(super) fn sheet(_theme: &Theme, state: &Look<SidebarState>) -> Style {
    let s = style()
        .position(Position::Fixed)
        .top(0)
        .bottom(0)
        .width(vars::WIDTH_SHEET)
        .max_width(pct(100))
        .padding(0)
        .gap(0)
        .background(vars::BACKGROUND)
        .color(vars::FOREGROUND);
    match state.side {
        SidebarSide::Left => s.left(0),
        SidebarSide::Right => s.right(0),
    }
}

/// The header section: its divider takes a pixel of the bottom padding.
pub(super) fn header(theme: &Theme, state: &Look<SidebarState>) -> Style {
    let s = section(theme, state);
    if !state.header_divider {
        return s;
    }
    s.padding_bottom(theme.get(&vars::SPACING_VAR) - 1.0)
        .border_bottom(1, vars::BORDER)
}

/// The header and footer sections of the panel: a column with 8 px of padding and gap.
pub(super) fn section(theme: &Theme, _state: &Look<SidebarState>) -> Style {
    let gap = theme.get(&vars::SPACING_VAR);
    style().flex_shrink(0).gap(gap).padding(gap)
}

/// The scrolling middle section of the panel.
pub(super) fn content(_theme: &Theme, _state: &Look<SidebarState>) -> Style {
    style().flex_grow(1).flex_shrink(1).min_height(0).gap(0)
}

/// The strip over the inner edge that takes the press of the rail.
pub(super) fn rail(_theme: &Theme, state: &Look<SidebarState>) -> Style {
    let s = style()
        .group()
        .position(Position::Absolute)
        .top(0)
        .bottom(0)
        .width(16)
        .z_index(20)
        .cursor(Cursor::EwResize);
    let s = if state.collapsible == SidebarCollapsible::Offcanvas && !state.open {
        s.hover(style().background(vars::BACKGROUND))
    } else {
        s
    };
    match state.side {
        SidebarSide::Left => s.right(-9),
        SidebarSide::Right => s.left(-9),
    }
}

/// The 2 px line of a hovered rail: on the panel's edge, or on the far edge of
/// the strip while the panel is out of view.
pub(super) fn rail_line(_theme: &Theme, state: &Look<SidebarState>) -> Style {
    let away = state.collapsible == SidebarCollapsible::Offcanvas && !state.open;
    let s = style()
        .position(Position::Absolute)
        .top(0)
        .bottom(0)
        .width(2)
        .group_hover(style().background(vars::BORDER));
    match (away, state.side) {
        (false, _) => s.left(8),
        (true, SidebarSide::Left) => s.right(-2),
        (true, SidebarSide::Right) => s.left(-2),
    }
}

/// The handle on the inner edge of a resizable sidebar: 4 px wide, with the border color while hovered.
pub(super) fn resize_handle(_theme: &Theme, state: &Look<SidebarState>) -> Style {
    let s = style()
        .position(Position::Absolute)
        .top(0)
        .bottom(0)
        .width(4)
        .z_index(20)
        .cursor(Cursor::EwResize)
        .hover(style().background(vars::BORDER))
        .focus_visible(style().outline(2, vars::RING));
    match state.side {
        SidebarSide::Left => s.right(0),
        SidebarSide::Right => s.left(0),
    }
}

/// The page: it takes the rest of the row; beside an inset sidebar it is a
/// card 8 px inside the edges, and next to the sidebar while that is open.
pub(super) fn inset(theme: &Theme, state: &Look<SidebarState>) -> Style {
    let s = style()
        .position(Position::Relative)
        .flex_direction(FlexDirection::Column)
        .flex_grow(1)
        .flex_shrink(1)
        .flex_basis(0)
        .min_width(0)
        .min_height(0)
        .align_items(Align::Stretch)
        .background(vars::PAGE)
        .color(color::TEXT);
    if state.variant != SidebarVariant::Inset || state.place != SidebarPlace::Docked {
        return s;
    }
    let gap = theme.get(&vars::SPACING_VAR);
    let near = if state.open { 0.0 } else { gap };
    let s = card_shadow(s.border_radius(vars::ITEM_RADIUS).margin_y(gap));
    match state.side {
        SidebarSide::Left => s.margin_right(gap).margin_left(near),
        SidebarSide::Right => s.margin_left(gap).margin_right(near),
    }
}

/// The sidebar's trigger: the button's own look, with no addition.
pub(super) fn trigger(_theme: &Theme, _state: &Look<SidebarState>) -> Style {
    style()
}

/// A group: a column of its label row and its body.
pub(super) fn group(theme: &Theme, _state: &Look<SidebarState>) -> Style {
    style()
        .position(Position::Relative)
        .flex_direction(FlexDirection::Column)
        .width(pct(100))
        .min_width(0)
        .padding(theme.get(&vars::SPACING_VAR))
}

/// A group's label row: 32 px of small, muted text that folds away in a
/// column of icons. The row of a group that can close is a button, one step
/// larger and in the panel's text color.
pub(super) fn group_label(theme: &Theme, state: &Look<SidebarGroupLabelState>) -> Style {
    let share = state.text_share;
    let s = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .flex_shrink(0)
        .height(32)
        .margin_top(-32.0 * (1.0 - share))
        .opacity(share)
        .padding_x(theme.get(&vars::SPACING_VAR))
        .border_radius(vars::ITEM_RADIUS)
        .font_size(theme.get(&font::SIZE_SMALL_VAR));
    if state.group.expanded.is_none() {
        return s.color(vars::FOREGROUND.with_alpha(0.7));
    }
    s.font_size(theme.get(&font::SIZE_SMALL_VAR) + 2.0)
        .color(vars::FOREGROUND)
        .hover(
            style()
                .background(vars::ACCENT)
                .color(vars::ACCENT_FOREGROUND),
        )
        .focus_visible(style().outline(2, vars::RING))
}

/// The chevron at the end of a group's label row.
pub(super) fn group_chevron(_theme: &Theme, state: &Look<SidebarGroupState>) -> Style {
    super::recipes_menu::chevron(state.expanded == Some(true), false)
        .margin_left(kivact_core::style::auto())
}

/// A group's description: one line of small, muted text under the label.
pub(super) fn group_description(theme: &Theme, _state: &Look<SidebarState>) -> Style {
    style()
        .flex_shrink(0)
        .padding_x(theme.get(&vars::SPACING_VAR))
        .font_size(theme.get(&font::SIZE_SMALL_VAR))
        .color(color::TEXT_MUTED)
        .single_line()
}

/// The place of a group's action, a 20 px square at the end of the label row.
pub(super) fn group_action(_theme: &Theme, _state: &Look<SidebarState>) -> Style {
    style()
        .position(Position::Absolute)
        .top(14)
        .right(12)
        .size(20, 20)
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
}

/// A group's body.
pub(super) fn group_content(theme: &Theme, _state: &Look<SidebarState>) -> Style {
    style()
        .position(Position::Relative)
        .flex_direction(FlexDirection::Column)
        .width(pct(100))
        .font_size(theme.get(&font::SIZE_SMALL_VAR))
}

/// A horizontal rule in the sidebar's border color, inset by 8 px.
pub(super) fn separator(theme: &Theme, _state: &Look<SidebarState>) -> Style {
    style()
        .height(1)
        .flex_shrink(0)
        .margin_x(theme.get(&vars::SPACING_VAR))
        .background(vars::BORDER)
}

/// A text field in the sidebar: full width, 32 px high, on the page color.
pub(super) fn input(_theme: &Theme, _state: &Look<SidebarState>) -> Style {
    style()
        .width(pct(100))
        .min_width(0)
        .height(32)
        .background(vars::PAGE)
}

/// The icon of a text field: 16 px, faded, 8 px inside the field.
pub(super) fn input_icon(theme: &Theme, _state: &Look<SidebarState>) -> Style {
    style()
        .position(Position::Absolute)
        .left(theme.get(&vars::SPACING_VAR))
        .top(0)
        .bottom(0)
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .opacity(0.5)
}

/// A loading placeholder row: 32 px high, with its parts centered.
pub(super) fn skeleton(theme: &Theme, _state: &Look<SidebarState>) -> Style {
    let gap = theme.get(&vars::SPACING_VAR);
    style()
        .align_items(Align::Center)
        .gap(gap)
        .height(32)
        .padding_x(gap)
}
