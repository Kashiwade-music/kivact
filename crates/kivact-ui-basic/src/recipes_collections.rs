//! Role: Lyra recipes of the collections: the list, the static
//! table, the toggle group and the button group, and the carousel.
//!
//! The looks of shadcn's table, toggle-group, button-group
//! and carousel recipes. The standard components draw them with
//! `kivact::ui::list`, `table`,
//! `toggle_group`, `button_group` and `carousel`.

use crate::color::{ACCENT, BORDER, FOREGROUND, INPUT, MUTED, MUTED_FOREGROUND};
use crate::recipe_parts::{self, ToggleLook, theme_ring, toggle_style};
use crate::variants::ToggleVariant;
use kivact::custom::PartState;
use kivact::interaction::ListItemState;
use kivact::motion::{Easing, Transition};
use kivact::style::{
    Align, Color, FlexDirection, Length, Overflow, Position, Style, TextAlign, Theme,
    TransitionProp, auto, pct, style,
};
use kivact::ui::theme::{
    ButtonGroupMemberKind, ButtonGroupMemberState, ButtonGroupState, ButtonGroupTheme,
    CarouselSurfaceState, CarouselTheme, ListTheme, Look, TableTheme, ToggleGroupItemState,
    ToggleGroupState, ToggleGroupTheme,
};
use kivact::ui::{ButtonVariant, ControlSize};
use kivact::view::{Orientation, ReadingDirection};

/// List rows: 32 px tall, 8 px inset, square corners, and the accent
/// behind a hovered or selected row.
fn list_item(_: &Theme, _: &Look<ListItemState>, base: Style) -> Style {
    base.padding_x(8.0)
        .min_height(32.0)
        .border_radius(0.0)
        .hover(style().background(ACCENT))
        .selected(style().background(ACCENT))
}

/// `text-xs`, muted.
fn list_description(_: &Theme, _: &Look<ListItemState>, _base: Style) -> Style {
    style().font_size(12.0).color(MUTED_FOREGROUND)
}

/// The static table: a full-width column of 12 px text that clips its rows.
fn table_root(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Column)
        .width(pct(100.0))
        .font_size(12.0)
        .line_height(16.0 / 12.0)
}

/// `mt-4 text-xs text-muted-foreground`, under the table as `caption-bottom`.
fn table_caption(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .margin_top(16)
        .align_items(Align::Center)
        .text_align(TextAlign::Center)
        .color(MUTED_FOREGROUND)
}

fn table_header(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style().flex_direction(FlexDirection::Column)
}

/// `[&_tr:last-child]:border-0`: the rule under the last row is cut off.
fn table_body(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Column)
        .overflow(Overflow::Hidden)
}

/// `border-t bg-muted/50 font-medium`.
fn table_footer(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Column)
        .overflow(Overflow::Hidden)
        .border_top(1.0, BORDER)
        .background(MUTED.with_alpha(0.5))
        .font_weight(500)
}

fn table_rows(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Column)
        .margin_bottom(-1)
}

fn table_row(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    recipe_parts::table_row()
}

fn table_head(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    recipe_parts::table_head()
}

fn table_cell(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    recipe_parts::table_cell()
}

/// The row of a toggle group: a column when vertical, a row reversed when
/// right-to-left, with the group's gap between the items.
fn toggle_group_root(_: &Theme, s: &Look<ToggleGroupState>, _base: Style) -> Style {
    let vertical = s.orientation == Orientation::Vertical;
    style()
        .flex_direction(if vertical {
            FlexDirection::Column
        } else if s.rtl {
            FlexDirection::RowReverse
        } else {
            FlexDirection::Row
        })
        .align_items(if vertical {
            Align::Stretch
        } else {
            Align::Center
        })
        .gap(s.gap.unwrap_or(8.0))
        .flex_shrink(0.0)
        .align_self(Align::Start)
}

/// A toggle of the group: a joined outline item drops the border it shares
/// with the one before it.
fn toggle_group_item(_: &Theme, s: &Look<ToggleGroupItemState>, _base: Style) -> Style {
    let variant = s.variant::<ToggleVariant>().unwrap_or_default();
    let joined = s.layout.gap == Some(0.0);
    let base = toggle_style(ToggleLook {
        outline: variant == ToggleVariant::Outline,
        size: s.toggle.size,
        pressed: s.toggle.pressed,
        joined,
    });
    if joined && variant == ToggleVariant::Outline && !s.first {
        if s.layout.orientation == Orientation::Vertical {
            base.border_top(0.0, Color::TRANSPARENT)
        } else if s.layout.rtl {
            base.border_right(0.0, Color::TRANSPARENT)
        } else {
            base.border_left(0.0, Color::TRANSPARENT)
        }
    } else {
        base
    }
}

/// The row of a button group (`flex w-fit items-stretch`): a column when
/// vertical, reversed when right-to-left, with 8 px between nested groups.
fn button_group_root(_: &Theme, s: &Look<ButtonGroupState>, _base: Style) -> Style {
    style()
        .flex_direction(if s.orientation == Orientation::Vertical {
            FlexDirection::Column
        } else if s.rtl {
            FlexDirection::RowReverse
        } else {
            FlexDirection::Row
        })
        .align_items(Align::Stretch)
        .width(Length::FitContent)
        .gap(if s.nested { 8.0 } else { 0.0 })
}

/// A control after the first has no border on the edge it shares with the one
/// before it (`border-l-0`), and the focused one draws its ring over its
/// neighbours.
fn button_group_control(_: &Theme, s: &Look<ButtonGroupMemberState>, _base: Style) -> Style {
    let base = style().focus_visible(style().z_index(10));
    let row = s.layout.orientation == Orientation::Horizontal;
    // `[&>input]:flex-1`.
    let base = if row && s.kind == ButtonGroupMemberKind::Field {
        base.width(auto()).flex_grow(1.0).min_width(0.0)
    } else {
        base
    };
    if s.first {
        base
    } else if !row {
        base.border_top(0.0, Color::TRANSPARENT)
    } else if s.layout.rtl {
        base.border_right(0.0, Color::TRANSPARENT)
    } else {
        base.border_left(0.0, Color::TRANSPARENT)
    }
}

/// The rule between two members: 1 px, across the group.
fn button_group_separator(_: &Theme, s: &Look<ButtonGroupState>, _base: Style) -> Style {
    let base = style()
        .flex_shrink(0.0)
        .align_self(Align::Stretch)
        .background(INPUT);
    if s.orientation == Orientation::Vertical {
        base.height(1.0).margin_x(1.0)
    } else {
        base.width(1.0).margin_y(1.0)
    }
}

/// `bg-muted px-2.5 text-xs font-medium`: a text cell of the group.
fn button_group_text(_: &Theme, _: &Look<ButtonGroupState>, _base: Style) -> Style {
    style()
        .align_items(Align::Center)
        .gap(8.0)
        .padding_x(10.0)
        .border(1.0, BORDER)
        .border_radius(0.0)
        .background(MUTED)
        .color(FOREGROUND)
        .font_size(12.0)
        .font_weight(500)
        .text_wrap(false)
}

fn carousel_root(t: &Theme, _: &Look<CarouselSurfaceState>, _base: Style) -> Style {
    style()
        .position(Position::Relative)
        .flex_direction(FlexDirection::Column)
        .focus_visible(theme_ring(t))
}

/// `gap-4` between the slides, gliding on a 300 ms cubic-bezier.
fn carousel_track(_: &Theme, _: &Look<CarouselSurfaceState>, _base: Style) -> Style {
    style().gap(16.0).transition(
        TransitionProp::All,
        Transition::tween(300.0, Easing::CubicBezier(0.4, 0.0, 0.2, 1.0)),
    )
}

fn carousel_viewport(_: &Theme, _: &Look<CarouselSurfaceState>, _base: Style) -> Style {
    style().flex_direction(FlexDirection::Column)
}

fn carousel_slide(_: &Theme, _: &Look<CarouselSurfaceState>, _base: Style) -> Style {
    style()
}

/// `absolute`, 48 px outside the track and in the middle of its side; the
/// button's own variant and size draw it.
fn carousel_control(s: &Look<CarouselSurfaceState>, previous: bool) -> Style {
    let base = style().position(Position::Absolute);
    if s.orientation == Orientation::Vertical {
        // `left-1/2 -translate-x-1/2`.
        let base = base.left(0.0).right(0.0).margin_x(auto());
        if previous {
            base.top(-48.0)
        } else {
            base.bottom(-48.0)
        }
    } else {
        // `inset-y-0 my-auto`.
        let base = base.top(0.0).bottom(0.0).margin_y(auto());
        if previous != (s.direction == ReadingDirection::Rtl) {
            base.left(-48.0)
        } else {
            base.right(-48.0)
        }
    }
}

fn carousel_previous(_: &Theme, s: &Look<CarouselSurfaceState>, _base: Style) -> Style {
    carousel_control(s, true)
}

fn carousel_next(_: &Theme, s: &Look<CarouselSurfaceState>, _base: Style) -> Style {
    carousel_control(s, false)
}

/// Installs the collection parts of the kit.
pub(crate) fn install(theme: Theme) -> Theme {
    theme
        .with(
            ListTheme::default()
                .item(list_item)
                .description(list_description),
        )
        .with(
            TableTheme::default()
                .root(table_root)
                .caption(table_caption)
                .rows(table_rows)
                .header(table_header)
                .body(table_body)
                .footer(table_footer)
                .row(table_row)
                .head(table_head)
                .cell(table_cell),
        )
        .with(
            ToggleGroupTheme::default()
                .root(toggle_group_root)
                .item(toggle_group_item),
        )
        .with(
            ButtonGroupTheme::default()
                .root(button_group_root)
                .control(button_group_control)
                .separator(button_group_separator)
                .text(button_group_text),
        )
        .with(
            CarouselTheme::default()
                .root(carousel_root)
                .viewport(carousel_viewport)
                .track(carousel_track)
                .slide(carousel_slide)
                .previous(carousel_previous)
                .next(carousel_next)
                .button_variant(ButtonVariant::Outline)
                .button_size(ControlSize::Small),
        )
}
