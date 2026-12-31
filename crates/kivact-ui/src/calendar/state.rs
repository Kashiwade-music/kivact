//! Role: State shared by the calendar's month panels.

use crate::calendar::CalendarCaption;
use crate::calendar::CalendarEvent;
use kivact_core::i18n::{CalendarDate, CalendarMonth};
use kivact_core::state::{Signal, Value};
use kivact_interaction::{CalendarGridApi, MonthSwipeApi};

/// The first and the last month a calendar can page to.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct MonthBounds {
    pub(super) first: Option<CalendarMonth>,
    pub(super) last: Option<CalendarMonth>,
}

/// Everything the month panels and their day cells share.
pub(super) struct Shared {
    pub(super) swipe: MonthSwipeApi,
    pub(super) cell_size: f64,
    pub(super) variants: kivact_core::view::Variants,
    /// The keyboard, selection and paging behavior.
    pub(super) grid: CalendarGridApi,
    /// The first shown month.
    pub(super) month: Signal<CalendarMonth>,
    pub(super) count: usize,
    pub(super) caption: CalendarCaption,
    pub(super) outside: Value<bool>,
    pub(super) today: Value<CalendarDate>,
    pub(super) fixed_weeks: Value<bool>,
    pub(super) week_numbers: Value<bool>,
    pub(super) day_note: Option<std::rc::Rc<dyn Fn(CalendarDate) -> Option<String>>>,
    pub(super) day_style: Option<std::rc::Rc<dyn Fn(CalendarDate) -> kivact_core::style::Style>>,
    pub(super) bounds: Value<MonthBounds>,
    pub(super) events: Value<Vec<CalendarEvent>>,
    pub(super) weekend:
        std::rc::Rc<dyn Fn(kivact_core::i18n::Weekday) -> Option<kivact_interaction::Tone>>,
    pub(super) year_navigation: Value<bool>,
    pub(super) month_title: Option<std::rc::Rc<dyn Fn(CalendarDate) -> String>>,
    pub(super) range: Value<Option<kivact_core::i18n::DateRange>>,
    pub(super) marks: std::rc::Rc<dyn Fn(CalendarDate) -> Option<kivact_interaction::Tone>>,
}
