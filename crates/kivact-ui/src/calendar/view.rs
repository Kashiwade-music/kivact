//! Role: The Calendar component and the month panels view it builds.

use super::state::{MonthBounds, Shared};
use crate::calendar::CalendarCaption;
use crate::calendar::CalendarEvent;
use crate::calendar::look::CalendarTheme;
use kivact_core::custom::Caller;
use kivact_core::i18n::{CalendarDate, CalendarMonth, DateRange, Weekday};
use kivact_core::state::{Callback, IntoValue, Signal, Value, memo, on_mount, signal};
use kivact_core::style::{Style, style};
use kivact_core::view::{Element, IntoView, LiveRegion, Node, Role, View, dynamic, node, row};
use kivact_interaction::{
    CalendarOptions, CalendarSelection, MonthSwipeApi, MonthSwipePhase, Tone, use_calendar_grid,
    use_month_swipe,
};
use kivact_macros::component;
use std::rc::Rc;

/// A month calendar (`Calendar`) for one day, several days or a range.
///
/// The signal decides what is chosen: `Option<CalendarDate>` holds one day,
/// `Vec<CalendarDate>` several days in calendar order, and `Option<DateRange>`
/// a range. The days form
/// a grid: the arrow keys move by a day or a week, Home and End go to the start
/// and end of the week, PageUp and PageDown move a month (a year with Shift),
/// and Enter, Space or a click chooses the day. Dates the
/// [`disabled_dates`](Calendar::disabled_dates) predicate rejects can be neither
/// focused nor chosen. The shown month is the calendar's own (it starts at
/// [`default_month`](Calendar::default_month), the month of the selection or
/// this month) and its arrows, captions and keys move it. Month and weekday
/// names come from the current locale; navigation labels use the
/// `calendar.previous`, `calendar.next`, `calendar.month` and `calendar.year`
/// messages.
///
/// - `month` is the first shown month, written by paging; `default_month` only
///   starts it. `number_of_months` shows several side by side.
/// - `min` and `max` are the first and last day that can be chosen; paging stops
///   at their months. `min_span` and `max_span` bound the days of a range.
/// - `caption` titles each month with a text, or with a select for the month, the
///   year or both. The years go from `min` to `max` (without them, the last
///   hundred).
///   `month_title` writes the text, `year_navigation` adds buttons for a year.
/// - `show_outside_days` (true) draws the days of the neighbouring months, as
///   far as the calendar can page to them.
///   `fixed_weeks` always draws six weeks, so the height does not change.
///   `show_week_numbers` numbers the weeks.
/// - `cell_size` is the side of a day in px; `touch` makes it at least 44.
/// - `day_note` writes a short text under a day, `day_style` styles a day, and
///   `marks`, `weekend` and `events` mark days with a tone or colored dots.
/// - `on_commit` and `on_activate` run when a choice is complete.
///
/// ```no_run
/// use kivact::i18n::{CalendarDate, Weekday};
/// use kivact::prelude::*;
///
/// fn nights() -> impl IntoView {
///     let chosen = signal(Vec::<CalendarDate>::new());
///     kivact::ui::calendar(chosen)
///         .cell_size(48.0)
///         .day_note(|day: CalendarDate| {
///             let price = if day.weekday() == Weekday::Saturday { "$120" } else { "$100" };
///             Some(price.to_owned())
///         })
/// }
/// ```
#[component]
pub fn calendar(
    selected: CalendarSelection,
    cell_size: Option<Value<f64>>,
    #[prop(default = false)] touch: bool,
    default_month: Option<CalendarMonth>,
    disabled_dates: Option<Rc<dyn Fn(CalendarDate) -> bool>>,
    #[prop(default = 1usize)] number_of_months: Value<usize>,
    #[prop(default = CalendarCaption::Label)] caption: Value<CalendarCaption>,
    #[prop(default = true)] show_outside_days: Value<bool>,
    week_start: Option<Value<Weekday>>,
    on_commit: Option<Callback<()>>,
    #[prop(default = false)] autofocus: Value<bool>,
    month: Option<Signal<CalendarMonth>>,
    today: Option<Value<CalendarDate>>,
    #[prop(default = None::<CalendarDate>)] min: Value<Option<CalendarDate>>,
    #[prop(default = None::<CalendarDate>)] max: Value<Option<CalendarDate>>,
    #[prop(default = 1u32)] min_span: Value<u32>,
    #[prop(default = None::<u32>)] max_span: Value<Option<u32>>,
    #[prop(default = false)] fixed_weeks: Value<bool>,
    #[prop(default = false)] show_week_numbers: Value<bool>,
    day_note: Option<Rc<dyn Fn(CalendarDate) -> Option<String>>>,
    day_style: Option<Rc<dyn Fn(CalendarDate) -> Style>>,
    marks: Option<Rc<dyn Fn(CalendarDate) -> Option<Tone>>>,
    events: Option<Value<Vec<CalendarEvent>>>,
    weekend: Option<Rc<dyn Fn(Weekday) -> Option<Tone>>>,
    #[prop(default = false)] year_navigation: Value<bool>,
    month_title: Option<Rc<dyn Fn(CalendarDate) -> String>>,
    #[prop(default = None::<DateRange>)] range: Value<Option<DateRange>>,
    on_activate: Option<Callback<CalendarDate>>,
    #[caller] caller: Caller,
) -> impl Element {
    let variants = caller.variants();
    let root = node().with_node(|root| root.role(Role::Group));
    let base = cell_size.unwrap_or_else(|| {
        memo(|| {
            kivact_core::style::use_theme()
                .get()
                .get(&crate::calendar::look::CELL_SIZE_VAR)
        })
    });
    let cell_size = if touch {
        memo(move || base.get().max(44.0))
    } else {
        base
    };
    let anchor = match selected {
        CalendarSelection::Single(value) => value.get_untracked(),
        CalendarSelection::Multiple(value) => value.with_untracked(|days| days.first().copied()),
        CalendarSelection::Range(value) => value.get_untracked().map(|r| r.start()),
    };
    let today: Value<CalendarDate> =
        today.unwrap_or_else(|| (move || CalendarDate::today()).into_value());
    let focus_day = anchor.unwrap_or_else(|| today.get_untracked());
    let month: Signal<CalendarMonth> =
        month.unwrap_or_else(|| signal(default_month.unwrap_or(focus_day.month_of())));
    let announcement = month_announcement(month);
    let swipe = use_month_swipe(month, min, max);
    let autofocus = initial_focus(autofocus);
    let disabled = disabled_rule(disabled_dates);
    let marks: Rc<dyn Fn(CalendarDate) -> Option<Tone>> = match marks {
        Some(marks) => marks,
        None => Rc::new(|_| None),
    };
    let weekend: Rc<dyn Fn(Weekday) -> Option<Tone>> = match weekend {
        Some(weekend) => weekend,
        None => Rc::new(|_| None),
    };
    let events: Value<Vec<CalendarEvent>> =
        events.unwrap_or_else(|| Vec::<CalendarEvent>::new().into_value());
    let rules = CalendarRules {
        disabled,
        min,
        max,
        min_span,
        max_span,
        on_commit,
        on_activate,
    };
    let shown = Shown {
        count: number_of_months,
        caption,
        bounds: month_bounds(caption, today, min, max),
        week_start,
        selection: selected,
        outside: show_outside_days,
        today,
        fixed_weeks,
        week_numbers: show_week_numbers,
        day_note,
        day_style,
        events,
        year_navigation,
        range,
        variants: variants.clone(),
        marks,
        weekend,
        month_title,
        cell_size,
    };
    let body = calendar_body(shown, month, rules, focus_day, autofocus, swipe);
    let status = kivact_core::view::node()
        .name(kivact_core::i18n::message_with(
            "calendar.showing_month",
            "Showing {month}",
            move || [("month", announcement.get())],
        ))
        .with_node(|n| n.role(Role::Status))
        .live_region(LiveRegion::Polite)
        .style(
            style()
                .position(kivact_core::style::Position::Absolute)
                .size(1, 1)
                .opacity(0.0),
        );
    crate::layer::with_base_recipe_style(
        root,
        |r: &CalendarTheme| r.root_recipe(),
        &variants,
        kivact_core::custom::PartState::default,
    )
    .part(swipe.area())
    .child((body, status))
}

/// The months a calendar can page to: those of `min` and `max`. A year select
/// needs an end on both sides, so without one they reach from a hundred
/// years ago to the end of this year.
fn month_bounds(
    caption: Value<CalendarCaption>,
    today: Value<CalendarDate>,
    min: Value<Option<CalendarDate>>,
    max: Value<Option<CalendarDate>>,
) -> Value<MonthBounds> {
    memo(move || {
        let ends = caption.get().selects_year().then(|| today.get().year());
        let first = ends.map(|year| CalendarMonth::new(year - 100, 1));
        let last = ends.map(|year| CalendarMonth::new(year, 12));
        MonthBounds {
            first: min.get().map(CalendarDate::month_of).or(first),
            last: max.get().map(CalendarDate::month_of).or(last),
        }
    })
}

/// The date rule a calendar applies to its days: none means every date is
/// enabled.
fn disabled_rule(
    rule: Option<Rc<dyn Fn(CalendarDate) -> bool>>,
) -> Rc<dyn Fn(CalendarDate) -> bool> {
    match rule {
        Some(rule) => rule,
        None => Rc::new(|_| false),
    }
}

/// The month a sheet shows first: the calendar's own shown month, or its
/// default month (or `fallback`), moved into its inclusive date bounds. The
/// sheet's wheels and title write the returned signal, which the calendar
/// shows.
pub(crate) fn sheet_month(calendar: &Calendar, fallback: CalendarMonth) -> Signal<CalendarMonth> {
    calendar.month.unwrap_or_else(|| {
        let mut month = calendar.default_month.unwrap_or(fallback);
        if let Some(min) = calendar.min.get_untracked() {
            month = month.max(min.month_of());
        }
        if let Some(max) = calendar.max.get_untracked() {
            month = month.min(max.month_of());
        }
        signal(month)
    })
}

/// The validator of a range the calendar offers: its inclusive bounds, its
/// day count and its disabled dates.
pub(crate) fn range_validator(calendar: &Calendar) -> impl Fn(DateRange) -> bool + use<> {
    let (min, max) = (calendar.min.clone(), calendar.max.clone());
    let (min_span, max_span) = (calendar.min_span.clone(), calendar.max_span.clone());
    let disabled = disabled_rule(calendar.disabled_dates.clone());
    move |range| {
        let (start, end) = (range.start(), range.end());
        let span = start.to_days().abs_diff(end.to_days()) + 1;
        min.get().is_none_or(|min| start >= min)
            && max.get().is_none_or(|max| end <= max)
            && !disabled(start)
            && !disabled(end)
            && span >= u64::from(min_span.get().max(1))
            && max_span.get().is_none_or(|max| span <= u64::from(max))
    }
}

/// What the next press of a range calendar does, for assistive technology.
fn range_prompt(
    grid: kivact_interaction::CalendarGridApi,
    selection: CalendarSelection,
) -> Option<Node> {
    if !matches!(selection, CalendarSelection::Range(_)) {
        return None;
    }
    let picking = grid.is_picking_range();
    let start = kivact_core::i18n::message("calendar.range.pick_start", "Pick a start date");
    let end = kivact_core::i18n::message("calendar.range.pick_end", "Pick an end date");
    Some(
        node()
            .role(Role::Status)
            .name(move || {
                if picking.get() {
                    end.get()
                } else {
                    start.get()
                }
            })
            .live_region(LiveRegion::Polite),
    )
}

struct CalendarRules {
    disabled: Rc<dyn Fn(CalendarDate) -> bool>,
    min: Value<Option<CalendarDate>>,
    max: Value<Option<CalendarDate>>,
    min_span: Value<u32>,
    max_span: Value<Option<u32>>,
    on_commit: Option<Callback<()>>,
    on_activate: Option<Callback<CalendarDate>>,
}

/// What the month body shows: the resolved presentation inputs of the calendar.
struct Shown {
    count: Value<usize>,
    caption: Value<CalendarCaption>,
    bounds: Value<MonthBounds>,
    week_start: Option<Value<Weekday>>,
    selection: CalendarSelection,
    outside: Value<bool>,
    today: Value<CalendarDate>,
    fixed_weeks: Value<bool>,
    week_numbers: Value<bool>,
    day_note: Option<Rc<dyn Fn(CalendarDate) -> Option<String>>>,
    day_style: Option<Rc<dyn Fn(CalendarDate) -> Style>>,
    events: Value<Vec<CalendarEvent>>,
    year_navigation: Value<bool>,
    range: Value<Option<DateRange>>,
    variants: kivact_core::view::Variants,
    marks: Rc<dyn Fn(CalendarDate) -> Option<Tone>>,
    weekend: Rc<dyn Fn(Weekday) -> Option<Tone>>,
    month_title: Option<Rc<dyn Fn(CalendarDate) -> String>>,
    cell_size: Value<f64>,
}

/// The shown month's announcement: its long name and year in the locale.
fn month_announcement(month: Signal<CalendarMonth>) -> Value<String> {
    let locale = kivact_core::i18n::use_locale();
    memo(move || {
        let month = month.get();
        locale.with(|locale| {
            format!(
                "{} {}",
                locale.month_name(month.month(), kivact_core::i18n::NameWidth::Long),
                month.year()
            )
        })
    })
}
/// Scope the one-shot initial calendar focus request to the mounted owner.
fn initial_focus(
    requested: Value<bool>,
) -> kivact_core::state::MachineHandle<super::navigation::FocusSnapshot> {
    kivact_core::state::machine(
        super::navigation::InitialFocus::Pending,
        move || super::navigation::FocusSnapshot {
            requested: requested.get(),
        },
        |_, grid| {
            grid.focus_active();
        },
    )
}
/// Build grid policy from independent disabled-date, range and activation inputs.
fn calendar_policy(
    rules: &CalendarRules,
    count: usize,
    week_start: Option<Weekday>,
    focus_day: CalendarDate,
) -> CalendarOptions {
    let (min, max) = (rules.min, rules.max);
    let mut policy = CalendarOptions::new()
        .disabled({
            let disabled = rules.disabled.clone();
            move |day| {
                disabled(day)
                    || min.get().is_some_and(|min| day < min)
                    || max.get().is_some_and(|max| day > max)
            }
        })
        .range_span(rules.min_span, rules.max_span)
        .months(count)
        .initial_focus(focus_day);
    if let Some(day) = week_start {
        policy = policy.week_start(day);
    }
    let on_commit = rules.on_commit;
    let on_activate = rules.on_activate;
    policy = policy.on_activate(move |day| {
        if let Some(commit) = on_commit {
            commit.call(());
        }
        if let Some(activate) = on_activate {
            activate.call(day);
        }
    });
    policy
}
/// Render the shared month panels and forward the initial focus event after mount.
fn month_panels(
    shared: Rc<Shared>,
    autofocus: kivact_core::state::MachineHandle<super::navigation::FocusSnapshot>,
) -> View {
    let (grid, swipe) = (shared.grid, shared.swipe);
    let names = Rc::new(super::caption::Names::new());
    let is_rtl = kivact_core::view::use_direction() == kivact_core::view::ReadingDirection::Rtl;
    let panels = (0..shared.count)
        .map(|index| {
            let (days, day_names) = (shared.clone(), names.clone());
            super::panel::month_panel(&shared, &names, index, move |month, first| {
                let entering = swipe.phase().get_untracked().entering(is_rtl);
                if index == 0 {
                    on_mount(move || {
                        autofocus.send(grid);
                        swipe.entered();
                    });
                }
                super::panel::month_weeks(&days, &day_names, month, first, entering)
            })
        })
        .collect::<Vec<_>>();
    row(panels)
        .style(
            style().gap(
                kivact_core::style::use_theme()
                    .get()
                    .get(&crate::calendar::look::MONTH_GAP_VAR),
            ),
        )
        .into_view()
}

/// Construct the reactive month body from independent calendar presentation inputs.
fn calendar_body(
    shown: Shown,
    month: Signal<CalendarMonth>,
    rules: CalendarRules,
    focus_day: CalendarDate,
    autofocus: kivact_core::state::MachineHandle<super::navigation::FocusSnapshot>,
    swipe: MonthSwipeApi,
) -> View {
    let Shown {
        count,
        caption,
        bounds,
        week_start,
        selection,
        outside,
        today,
        fixed_weeks,
        week_numbers,
        day_note,
        day_style,
        events,
        year_navigation,
        range,
        variants,
        marks,
        weekend,
        month_title,
        cell_size,
    } = shown;
    dynamic(
        move || {
            (
                count.get().clamp(1, 12),
                caption.get(),
                week_start.map(|day| day.get()),
                cell_size.get(),
            )
        },
        move |(count, caption, week_start, cell_size)| {
            let policy =
                calendar_policy(&rules, count, week_start, focus_day).activation_guard(move |_| {
                    !matches!(swipe.phase().get(), MonthSwipePhase::Released { .. })
                });
            let grid = use_calendar_grid(month, selection, policy);
            let shared = Rc::new(Shared {
                swipe,
                cell_size,
                variants: variants.clone(),
                grid,
                month,
                count,
                caption,
                bounds,
                outside,
                today,
                fixed_weeks,
                week_numbers,
                day_note: day_note.clone(),
                day_style: day_style.clone(),
                marks: marks.clone(),
                events,
                weekend: weekend.clone(),
                year_navigation,
                month_title: month_title.clone(),
                range,
            });
            let panels = month_panels(shared, autofocus);
            kivact_core::view::column((
                range_prompt(grid, selection),
                panels,
                kivact_core::view::node()
                    .role(Role::Status)
                    .name(grid.selection_status())
                    .live_region(LiveRegion::Polite),
            ))
        },
    )
    .into_view()
}
