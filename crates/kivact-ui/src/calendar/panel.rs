//! Role: One month of the calendar: caption, weekday row and day cells.

use super::caption::{Names, title};
use super::state::Shared;
use crate::calendar::look::{CalendarDayVisual, CalendarTheme};
use crate::layer::with_recipe_style;
use crate::{ButtonVariant, ControlSize};
use kivact_core::custom::{Part, PartState};
use kivact_core::i18n::{CalendarDate, CalendarMonth, Weekday};
use kivact_core::state::{Value, memo};
use kivact_core::style::{Align, FlexDirection, Justify, Position, pct, style};
use kivact_core::view::{Element, Node, column, dynamic, node, row, text};
use kivact_core::view::{IntoView, Role, View, show};
use kivact_interaction::{MonthSwipeApi, MonthSwipePhase};
use std::rc::Rc;

/// A ghost icon button of the caption row, as large as a day, behind a paging
/// part; `blocked` at the first or last month.
fn nav_button(
    glyph: &'static str,
    name: Value<String>,
    paging: Part<PartState>,
    blocked: Value<bool>,
    side: f64,
) -> View {
    crate::button(name)
        .variant(ButtonVariant::Ghost)
        .hide_label(true)
        .icon(kivact_core::view::icon(glyph))
        .size(ControlSize::Small)
        .disabled(blocked)
        .with_node(|root| root.part(paging))
        .style(style().size(side, side))
        .into_view()
}

fn spacer(size: f64) -> Node {
    node().style(style().size(size, size).flex_shrink(0))
}

/// The month at `index`: its caption stays mounted (and keeps the focus of its
/// buttons) while the weeks below follow the shown month.
pub(super) fn month_panel(
    shared: &Rc<Shared>,
    names: &Rc<Names>,
    index: usize,
    weeks: impl Fn(CalendarMonth, Weekday) -> View + 'static,
) -> Node {
    let base = shared.month;
    let first_day = shared.grid.week_start();
    let month = memo(move || base.get().add_months(index as i32));
    let columns = if shared.week_numbers.get() { 8.0 } else { 7.0 };
    with_recipe_style(
        column((
            month_caption(shared, names, index, month),
            dynamic(
                move || (month.get(), first_day.get()),
                move |(month, first)| weeks(month, first),
            ),
        ))
        .style(
            style()
                .gap(
                    kivact_core::style::use_theme()
                        .get()
                        .get(&crate::calendar::look::MONTH_GAP_VAR),
                )
                .width(shared.cell_size * columns)
                .flex_shrink(0),
        ),
        |r: &CalendarTheme| r.month_recipe(),
        &shared.variants,
        PartState::default,
    )
}

/// The weekday row and the weeks of `month`.
pub(super) fn month_weeks(
    shared: &Rc<Shared>,
    names: &Rc<Names>,
    month: CalendarMonth,
    first: Weekday,
    entering: f64,
) -> View {
    let (grid, swipe) = (shared.grid, shared.swipe);
    let rows = month
        .weeks(first, if shared.fixed_weeks.get() { 6 } else { 0 })
        .into_iter()
        .map(|week| {
            row((
                week_number(shared, &week),
                week.into_iter()
                    .map(|day| day_cell(shared, month, day))
                    .collect::<Vec<_>>(),
            ))
            .with_node(|root| root.part(grid.row()))
            .style(
                style().margin_top(
                    kivact_core::style::use_theme()
                        .get()
                        .get(&crate::calendar::look::WEEK_GAP_VAR),
                ),
            )
            .style(move || week_motion(swipe.phase().get(), entering))
            .into_view()
        })
        .collect::<Vec<_>>();
    column((weekday_row(shared, names, first), rows))
        .with_node(|root| root.part(grid.grid()))
        .name(format!("{}-{:02}", month.year(), month.month()))
        .style(style().overflow(kivact_core::style::Overflow::Hidden))
        .into_view()
}

/// The names of the days above their columns, `first` first.
fn weekday_row(shared: &Rc<Shared>, names: &Rc<Names>, first: Weekday) -> Node {
    let locale = kivact_core::i18n::use_locale();
    let headers = (0..7)
        .map(|c| {
            with_recipe_style(
                node()
                    .child(text(names.weekday(first.days_after(c))))
                    .role(Role::ColumnHeader)
                    .name(move || {
                        locale
                            .get()
                            .weekday_name(first.days_after(c), kivact_core::i18n::NameWidth::Long)
                    }),
                |r: &CalendarTheme| r.weekday_recipe(),
                &shared.variants,
                PartState::default,
            )
            .style(style().width(shared.cell_size))
            .into_view()
        })
        .collect::<Vec<_>>();
    let side = shared.cell_size;
    let grid = shared.grid;
    row((
        show(shared.week_numbers, move || {
            node().style(style().width(side))
        }),
        headers,
    ))
    .with_node(|root| root.part(grid.row()))
}

/// The number of a week before its days, while the calendar shows them.
fn week_number(shared: &Rc<Shared>, week: &[CalendarDate; 7]) -> View {
    let number = number_of_week(week);
    let side = shared.cell_size;
    let variants = shared.variants.clone();
    show(shared.week_numbers, move || {
        with_recipe_style(
            node().child(text(format!("{number:02}"))),
            |r: &CalendarTheme| r.week_number_recipe(),
            &variants,
            PartState::default,
        )
        .style(style().size(side, side).flex_shrink(0))
    })
    .into_view()
}

/// The number of `week` in its year. Weeks from Monday count from the first
/// week with four days in the year (ISO 8601); other weeks count from the week
/// of January 1.
fn number_of_week(week: &[CalendarDate; 7]) -> i64 {
    let days_of_new_year = if week[0].weekday() == Weekday::Monday {
        4
    } else {
        1
    };
    let deciding = week[7 - days_of_new_year];
    let january = CalendarDate::new(deciding.year(), 1, 1);
    (deciding.to_days() - january.to_days()) / 7 + 1
}

/// The weeks follow a touch swipe's finger and, when the swipe turned the
/// month, spring in from the side it brought the new month from.
fn week_motion(swipe: MonthSwipePhase, entering: f64) -> kivact_core::style::Style {
    let shift = swipe.shift();
    let base = style().translate_x(shift);
    if entering == 0.0 || matches!(swipe, MonthSwipePhase::Dragging { .. }) {
        return base;
    }
    base.enter(style().translate_x(entering)).transition(
        kivact_core::style::TransitionProp::All,
        kivact_core::motion::Transition::spring(kivact_core::motion::Spring {
            stiffness: 246.7,
            damping: 31.4,
            mass: 1.0,
            rest: 1e-3,
        }),
    )
}

/// One day: a band behind a button, as calendar.tsx draws a range.
fn day_cell(shared: &Rc<Shared>, month: CalendarMonth, day: CalendarDate) -> View {
    if day.month_of() == month {
        return day_node(shared, month, day).into_view();
    }
    let cell_size = shared.cell_size;
    let (outside, bounds) = (shared.outside, shared.bounds);
    let is_shown = memo(move || {
        let bounds = bounds.get();
        outside.get()
            && bounds.first.is_none_or(|first| day.month_of() >= first)
            && bounds.last.is_none_or(|last| day.month_of() <= last)
    });
    let shared = shared.clone();
    show(is_shown, move || day_node(&shared, month, day))
        .fallback(move || spacer(cell_size))
        .into_view()
}

/// `state` of a `day` that `range` covers.
fn in_range(
    mut state: kivact_interaction::CalendarDayState,
    day: CalendarDate,
    range: kivact_core::i18n::DateRange,
) -> kivact_interaction::CalendarDayState {
    use kivact_interaction::{CalendarSpan, DaySelection};
    (state.selection, state.span) = match (day == range.start(), day == range.end()) {
        (true, true) => (DaySelection::Edge, CalendarSpan::None),
        (true, false) => (DaySelection::Edge, CalendarSpan::Start),
        (false, true) => (DaySelection::Edge, CalendarSpan::End),
        (false, false) => (DaySelection::Inside, CalendarSpan::Middle),
    };
    state
}

fn day_node(shared: &Rc<Shared>, month: CalendarMonth, day: CalendarDate) -> Node {
    let swipe = shared.swipe;
    let cell = shared.grid.cell(month, day);
    let observed = cell.state();
    let range = shared.range;
    let marked = memo(move || {
        let state = observed.get();
        match range.get() {
            Some(range) if day >= range.start() && day <= range.end() => {
                in_range(state, day, range)
            }
            _ => state,
        }
    });
    let cell_size = shared.cell_size;
    let in_month = day.month_of() == month;
    let today = shared.today;
    let marks = shared.marks.clone();
    let weekend = shared.weekend.clone();
    let visual = memo(move || CalendarDayVisual {
        date: day,
        cell_size,
        day: marked.get(),
        today: day == today.get(),
        in_month,
        mark: marks(day).or_else(|| weekend(day.weekday())),
    });
    let note = shared
        .day_note
        .as_ref()
        .filter(|_| in_month)
        .and_then(|note| note(day));
    let shown_note = note.clone().map(|note| {
        with_recipe_style(
            node().child(text(note)),
            |r: &CalendarTheme| r.note_recipe(),
            &shared.variants,
            move || visual.get(),
        )
    });
    let button = with_recipe_style(
        interactive_day(swipe)
            .with_node(|root| {
                let root = root.part(cell);
                // The day names the cell, so the note has to be said beside it.
                match note {
                    Some(note) => root.description(note),
                    None => root,
                }
            })
            .selected(move || marked.get().selection != kivact_interaction::DaySelection::None)
            .child(text(day.day().to_string()))
            .child(shown_note)
            .child(event_marks(shared, day, marked)),
        |r: &CalendarTheme| r.day_recipe(),
        &shared.variants,
        move || visual.get(),
    )
    .style(style().size(cell_size, cell_size));
    let button = match shared.day_style.clone() {
        Some(day_style) => button.style(move || day_style(day)),
        None => button,
    };
    let band = with_recipe_style(
        node(),
        |r: &CalendarTheme| r.range_recipe(),
        &shared.variants,
        move || visual.get(),
    );
    node().child(band).child(button).style(
        style()
            .position(Position::Relative)
            .size(shared.cell_size, shared.cell_size)
            .flex_shrink(0),
    )
}

fn event_marks(
    shared: &Shared,
    day: CalendarDate,
    marked: kivact_core::state::Value<kivact_interaction::CalendarDayState>,
) -> Node {
    let events = shared.events;
    let variants = shared.variants.clone();
    let contents = dynamic(
        move || {
            events
                .get()
                .into_iter()
                .filter(|event| event.date == day)
                .take(3)
                .collect::<Vec<_>>()
        },
        move |events| {
            events
                .into_iter()
                .map(|event| {
                    with_recipe_style(
                        node(),
                        |r: &CalendarTheme| r.event_recipe(),
                        &variants,
                        move || crate::calendar::look::CalendarEventVisual {
                            color: event.color,
                            selected: marked.get().selection
                                == kivact_interaction::DaySelection::Edge,
                        },
                    )
                    .into_view()
                })
                .collect::<Vec<_>>()
        },
    );
    with_recipe_style(
        node().child(contents),
        |r: &CalendarTheme| r.events_recipe(),
        &shared.variants,
        PartState::default,
    )
}

/// Render month/year paging and the theme-owned caption row.
fn month_caption(
    shared: &Rc<Shared>,
    names: &Rc<Names>,
    index: usize,
    month: Value<CalendarMonth>,
) -> Node {
    let rtl = kivact_core::view::use_direction() == kivact_core::view::ReadingDirection::Rtl;
    let (back, forward) = if rtl {
        ("chevron-right", "chevron-left")
    } else {
        ("chevron-left", "chevron-right")
    };
    let grid = shared.grid;
    let (bounds, side) = (shared.bounds, shared.cell_size);
    let (first, ahead) = (shared.month, shared.count as i32 - 1);
    let at_first = memo(move || bounds.get().first.is_some_and(|bound| first.get() <= bound));
    let at_last = memo(move || {
        let last = first.get().add_months(ahead);
        bounds.get().last.is_some_and(|bound| last >= bound)
    });
    let previous = if index == 0 {
        nav_button(back, names.previous, grid.previous_month(), at_first, side)
    } else {
        spacer(shared.cell_size).into_view()
    };
    let next = if index + 1 == shared.count {
        nav_button(forward, names.next, grid.next_month(), at_last, side)
    } else {
        spacer(shared.cell_size).into_view()
    };
    let previous_year = show(shared.year_navigation, move || {
        nav_button(
            "chevrons-left",
            kivact_core::i18n::message("calendar.previous_year", "Previous year"),
            grid.previous_year(),
            at_first,
            side,
        )
    });
    let next_year = show(shared.year_navigation, move || {
        nav_button(
            "chevrons-right",
            kivact_core::i18n::message("calendar.next_year", "Next year"),
            grid.next_year(),
            at_last,
            side,
        )
    });
    let caption = row((
        previous_year,
        previous,
        node().child(title(shared, index, month)).style(
            style()
                .flex_grow(1)
                .flex_direction(FlexDirection::Row)
                .justify_content(Justify::Center)
                .align_items(Align::Center),
        ),
        next,
        next_year,
    ))
    .style(
        style()
            .flex_direction(if rtl {
                FlexDirection::RowReverse
            } else {
                FlexDirection::Row
            })
            .align_items(Align::Center)
            .height(shared.cell_size)
            .width(pct(100)),
    );
    with_recipe_style(
        caption,
        |r: &CalendarTheme| r.caption_recipe(),
        &shared.variants,
        PartState::default,
    )
}

fn interactive_day(swipe: MonthSwipeApi) -> Node {
    node().part(swipe.day())
}
