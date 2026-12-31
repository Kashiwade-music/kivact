//! Role: Lyra recipes of the overlay parts: select, tooltip and hover card.
//!
//! The looks of select.tsx, tooltip.tsx and hover-card.tsx. The menu recipes
//! are in `recipes_menu`; the dialog, command palette and combobox recipes are
//! in the `recipes_overlays_*` modules. All of them are installed from here.

use crate::color::{BACKGROUND, FOREGROUND, INPUT, MUTED, MUTED_FOREGROUND, POPOVER};
use crate::recipe_parts::{
    field_fill, group_label_style, list_separator, option_row, popover_surface, popup_motion,
    shadow_md, surface_style, theme_ring, with_focus, with_invalid,
};
use crate::variants::SelectVariant;
use kivact::custom::PartState;
use kivact::geometry::Edge;
use kivact::interaction::{ListItemState, PopupState};
use kivact::style::{Align, FlexDirection, Justify, Position, Style, Theme, ThemeMode, pct, style};
use kivact::ui::ControlSize;
use kivact::ui::theme::{
    CalendarCaptionSelect, HoverCardSurfaceState, HoverCardTheme, Look, ScrollArrowState,
    SelectSurfaceState, SelectTheme, SelectTriggerState, TooltipArrowState, TooltipState,
    TooltipTheme,
};
use kivact::view::{OverlayAlign, Placement};

/// select.tsx's trigger, a bordered field with its text muted while it shows
/// the placeholder; native-select.tsx's for [`SelectVariant::Native`], whose
/// placeholder is an option in the color of the others.
fn select_trigger(t: &Theme, s: &Look<SelectTriggerState>, _base: Style) -> Style {
    if s.variant::<CalendarCaptionSelect>().is_some() {
        return caption_select(t);
    }
    let dark = t.mode() == ThemeMode::Dark;
    let native = s.variant::<SelectVariant>() == Some(SelectVariant::Native);
    let base = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .justify_content(Justify::SpaceBetween)
        .flex_shrink(0.0)
        // `data-[size=default]:h-8 data-[size=sm]:h-7`, like input and button.
        .height(match s.size {
            ControlSize::ExtraSmall => 24.0,
            ControlSize::Small => 28.0,
            ControlSize::Medium => 32.0,
            ControlSize::Large => 36.0,
        })
        .padding_left(10.0)
        .padding_y(8.0)
        .border_radius(0.0)
        .border(1.0, INPUT)
        .background(field_fill(dark))
        .color(if s.placeholder && !native {
            MUTED_FOREGROUND
        } else {
            FOREGROUND
        })
        .font_size(12.0)
        .text_wrap(false);
    let base = if native {
        // `pr-8` with the chevron at `right-2.5` of the border box.
        base.gap(7.0).padding_right(9.0)
    } else {
        base.gap(6.0).padding_right(8.0)
    };
    let base = if dark {
        base.hover(style().background(INPUT.with_alpha(0.5)))
    } else {
        base
    };
    // Over a list with a search field it is an outline button.
    let base = match (s.searchable, dark) {
        (true, true) => base.hover(style().background(INPUT.with_alpha(0.5))),
        (true, false) => {
            let base = base.hover(style().background(MUTED));
            if s.open { base.background(MUTED) } else { base }
        }
        (false, _) => base,
    };
    let base = with_focus(base, t);
    if s.invalid {
        with_invalid(base, dark, 1.0)
    } else {
        base
    }
}

/// The month and year selects of a calendar's caption: `flex items-center gap-1
/// text-sm font-medium`, a title with a chevron.
fn caption_select(t: &Theme) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(4.0)
        .font_size(14.0)
        .line_height(20.0 / 14.0)
        .font_weight(500)
        .color(FOREGROUND)
        .text_wrap(false)
        .focus_visible(theme_ring(t))
}

/// The floating list: [`surface_style`] at least 144 px wide, 320 px high at
/// most. One that lies over its trigger appears at once.
fn select_surface(_: &Theme, s: &Look<SelectSurfaceState>, _base: Style) -> Style {
    let base = surface_style().min_width(144.0).max_height(320.0);
    if s.item_aligned {
        base
    } else {
        popup_motion(base, s.side)
    }
}

/// `py-1` around a 16 px chevron, over the first or the last rows.
fn select_scroll_arrow(_: &Theme, s: &Look<ScrollArrowState>, _base: Style) -> Style {
    let arrow = style()
        .position(Position::Absolute)
        .left(0.0)
        .right(0.0)
        .align_items(Align::Center)
        .padding_y(4.0)
        .background(POPOVER);
    if s.edge == Edge::Top {
        arrow.top(0.0)
    } else {
        arrow.bottom(0.0)
    }
}

/// The heading over a group.
fn select_group_label(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    group_label_style()
}

/// The line between groups.
fn select_separator(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    list_separator()
}

fn select_option(_: &Theme, s: &Look<ListItemState>, _base: Style) -> Style {
    option_row(s.active)
}

/// The 16 px box of a `check` at a row's right, in the row's color.
fn select_check(_: &Theme, _: &Look<ListItemState>, _base: Style) -> Style {
    style()
        .position(Position::Absolute)
        .right(8.0)
        .top(pct(50.0) - 8.0)
        .size(16.0, 16.0)
}

/// The box of the trigger's `chevron-down` icon.
fn select_indicator(_: &Theme, s: &Look<PopupState>, _base: Style) -> Style {
    let side = if s.variant::<CalendarCaptionSelect>().is_some() {
        14.0
    } else {
        16.0
    };
    style()
        .size(side, side)
        .flex_shrink(0.0)
        .color(MUTED_FOREGROUND)
}

fn select_description(_: &Theme, _: &Look<ListItemState>, _base: Style) -> Style {
    style().color(MUTED_FOREGROUND)
}

/// tooltip.tsx: `inline-flex center gap-1.5 px-3 py-1.5 text-xs` in `bg-foreground`.
fn tooltip_surface(_: &Theme, s: &Look<TooltipState>, _base: Style) -> Style {
    let base = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(6.0)
        .max_width(320.0)
        .padding_x(12.0)
        .padding_y(6.0)
        .border_radius(0.0)
        .background(FOREGROUND)
        .color(BACKGROUND)
        .font_size(12.0)
        .line_height(16.0 / 12.0);
    // `has-data-[slot=kbd]:pr-1.5`.
    let base = if s.shortcut {
        base.padding_right(6.0)
    } else {
        base
    };
    popup_motion(base, s.side)
}

/// The label and its key caps: `gap-1.5`.
fn tooltip_shortcut_row(_: &Theme, _: &Look<TooltipState>, _base: Style) -> Style {
    style().gap(6.0).align_items(Align::Center)
}

/// tooltip.tsx's arrow: a `size-2.5` square in `bg-foreground`, turned 45°,
/// half out of the edge toward the trigger.
fn tooltip_arrow(_: &Theme, s: &Look<TooltipArrowState>, _base: Style) -> Style {
    const SIDE: f64 = 10.0;
    let base = style()
        .position(Position::Absolute)
        .size(SIDE, SIDE)
        .rotate(45.0)
        .background(FOREGROUND);
    let along = s.offset - SIDE / 2.0;
    match s.side {
        // `-bottom-2.5 translate-y-[calc(-50%-2px)]`.
        Edge::Top => base.left(along).top(pct(100.0) - 7.0),
        // `top-1 translate-y-[calc(-50%-2px)]`.
        Edge::Bottom => base.left(along).top(-3.0),
        // `top-1/2! -right-1 -translate-y-1/2`.
        Edge::Left => base.top(pct(50.0) - SIDE / 2.0).left(pct(100.0) - 6.0),
        // `top-1/2! -left-1 -translate-y-1/2`.
        Edge::Right => base.top(pct(50.0) - SIDE / 2.0).left(-4.0),
    }
}

/// hover-card.tsx: `w-64 p-2.5 shadow-md` on the popover surface.
fn hover_card_surface(_: &Theme, s: &Look<HoverCardSurfaceState>, _base: Style) -> Style {
    let base = shadow_md(popover_surface())
        .flex_direction(FlexDirection::Column)
        .line_height(1.625)
        .width(256.0)
        .max_width(pct(100.0))
        .padding(10.0);
    popup_motion(base, s.side)
}

/// The overlay recipes: select, tooltip and hover card, and the menu, dialog, command palette and combobox recipes.
pub(crate) fn install(theme: Theme) -> Theme {
    let theme = theme
        .with(
            SelectTheme::default()
                .trigger(select_trigger)
                .surface(select_surface)
                .group_label(select_group_label)
                .separator(select_separator)
                .item_aligned(true)
                .scroll_arrow(select_scroll_arrow)
                .scroll_arrows(true)
                .option(select_option)
                .check(select_check)
                .indicator(select_indicator)
                .description(select_description),
        )
        .with(
            TooltipTheme::default()
                .surface(tooltip_surface)
                .arrow(tooltip_arrow)
                .shortcut_row(tooltip_shortcut_row),
        )
        .with(
            HoverCardTheme::default()
                .surface(hover_card_surface)
                .placement(
                    Placement::Below
                        .align(OverlayAlign::Center)
                        .offset(4.0)
                        .align_offset(4.0),
                ),
        );
    let theme = crate::recipes_menu::install(theme);
    let theme = crate::recipes_overlays_dialog::install(theme);
    let theme = crate::recipes_overlays_command::install(theme);
    crate::recipes_overlays_combobox::install(theme)
}
