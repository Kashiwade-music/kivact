//! Role: Lyra calendar panels, day cells and range-band recipes.
//!
//! The looks of calendar.tsx: the panel, its caption, its month, the band of a
//! range and the day cells.

use crate::color::{FOREGROUND, MUTED, MUTED_FOREGROUND, PRIMARY, PRIMARY_FOREGROUND};
use crate::recipe_parts::wide_focus_ring;
use kivact::custom::PartState;
use kivact::interaction::{CalendarSpan, DaySelection};
use kivact::style::{
    Align, Color, FlexDirection, Justify, Position, Style, Theme, ThemeMode, style,
};
use kivact::ui::theme::{CalendarDayVisual, CalendarTheme, Look, calendar};

/// `text-[0.8rem]` in the line height of `text-xs/relaxed` around it.
const SMALL: (f64, f64) = (12.8, 1.625);

/// `flex gap-4 p-2`: the panel holds its months side by side, on the surface
/// around it.
fn root(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .flex_direction(FlexDirection::Row)
        .gap(calendar::MONTH_GAP)
        .padding(8.0)
        .flex_shrink(0.0)
        .color(FOREGROUND)
        .font_size(12.0)
        .align_self(Align::Start)
}

/// A month: its caption 16 px above its weeks.
fn month(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style().gap(16.0).flex_shrink(0.0)
}

/// `text-sm font-medium`.
fn caption(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .font_size(14.0)
        .line_height(20.0 / 14.0)
        .font_weight(500)
}

fn weekday(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .font_size(SMALL.0)
        .line_height(SMALL.1)
        .align_items(Align::Center)
        .color(MUTED_FOREGROUND)
}

fn week_number(_: &Theme, _: &Look<PartState>, _base: Style) -> Style {
    style()
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .font_size(SMALL.0)
        .line_height(SMALL.1)
        .color(MUTED_FOREGROUND)
}

/// The band behind a range, under the primary squares of its ends too.
fn range(_: &Theme, s: &Look<CalendarDayVisual>, _base: Style) -> Style {
    let side = if s.day.span == CalendarSpan::None {
        0.0
    } else {
        s.cell_size
    };
    style()
        .position(Position::Absolute)
        .left(0.0)
        .top(0.0)
        .size(side, side)
        .background(MUTED)
}

/// A day: a square in the primary color when it is chosen or an end of a range,
/// muted in a range and on today, muted-foreground outside the month.
fn day(t: &Theme, s: &Look<CalendarDayVisual>, _base: Style) -> Style {
    let state = &s.day;
    let is_edge = state.selection == DaySelection::Edge;
    let is_inside = state.span == CalendarSpan::Middle;
    let (fill, color) = if is_edge {
        (PRIMARY, PRIMARY_FOREGROUND)
    } else if is_inside || (s.today && s.in_month) {
        (MUTED, FOREGROUND)
    } else if !s.in_month || state.disabled {
        (Color::TRANSPARENT, MUTED_FOREGROUND)
    } else {
        (Color::TRANSPARENT, FOREGROUND)
    };
    let cell = style()
        .position(Position::Absolute)
        .left(0.0)
        .top(0.0)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .gap(4.0)
        .font_size(12.0)
        .line_height(1.0)
        .text_wrap(false)
        .background(fill)
        .color(color)
        .focus_visible(wide_focus_ring());
    if state.disabled {
        return cell.opacity(0.5);
    }
    if is_edge {
        return cell;
    }
    // `variant="ghost"`: `hover:bg-muted dark:hover:bg-muted/50`.
    let hover = if t.mode() == ThemeMode::Dark {
        MUTED.with_alpha(0.5)
    } else {
        MUTED
    };
    cell.hover(style().background(hover).color(FOREGROUND))
}

/// `[&>span]:text-xs [&>span]:opacity-70`.
fn note(_: &Theme, _: &Look<CalendarDayVisual>, _base: Style) -> Style {
    style()
        .font_size(12.0)
        .line_height(16.0 / 12.0)
        .opacity(0.7)
}

/// Installs the calendar parts of the kit.
pub(crate) fn install(theme: Theme) -> Theme {
    theme.with(
        CalendarTheme::default()
            .root(root)
            .month(month)
            .caption(caption)
            .weekday(weekday)
            .week_number(week_number)
            .day(day)
            .note(note)
            .range(range),
    )
}
