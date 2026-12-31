//! Catalog page of Date Picker: a button or a text field that opens a calendar.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::i18n::{CalendarDate, DateRange, DateStyle, TimeOfDay, TimeStyle, Weekday};
use kivact::prelude::*;
use kivact::ui::{CalendarCaption, DateRangePreset};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("date-picker", "Date Picker", "Components", include_str!("date_picker.rs"))
        .description("Chooses a day or a range from a calendar in a popover. attach(button) opens it from a button of your own, which shows the date as you like; without attach the date is typed in a text field.")
        .usage("use kivact::prelude::*;\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Start)
        .example(Example::new(
            "basic",
            "Basic",
            "Pressing the button opens the calendar, and picking a day closes it.",
            basic,
        ))
        .example(Example::new(
            "range",
            "Range Picker",
            "The value is an Option<DateRange>. It is written on the second press.",
            range,
        ))
        .example(Example::new(
            "presets",
            "Presets",
            "presets(..) puts ranges next to the calendar. Each one is computed when it is pressed.",
            presets,
        ))
        .example(Example::new(
            "birth",
            "Date of Birth",
            "calendar(..) configures the calendar in the popover, here with a month and a year select.",
            birth,
        ))
        .example(Example::new(
            "input",
            "Input",
            "A date can also be typed. Arrow Down or the button opens the calendar, and an invalid date says why.",
            input,
        ))
        .example(Example::new(
            "time",
            "Time Picker",
            "A date picker next to a time field.",
            time,
        ))
        .example(Example::new(
            "weekdays",
            "Weekdays Only",
            "disabled_dates of the calendar says which days cannot be chosen. min and max bound the days.",
            weekdays,
        ))
}

// example: basic
fn basic() -> impl IntoView {
    let date = signal(None::<CalendarDate>);
    kivact::ui::date_input(date)
        .label("Date")
        .attach(date_button(date).style(style().width(212)))
}
// end example

// example: range
fn range() -> impl IntoView {
    let start = CalendarDate::new(CalendarDate::today().year(), 1, 20);
    let value = signal(Some(DateRange::new(start, start.add_days(20))));
    field(
        "Date Picker Range",
        kivact::ui::date_range_input(value)
            .label("Date Picker Range")
            .attach(range_button(value)),
    )
    .style(style().width(240))
}
// end example

// example: presets
fn presets() -> impl IntoView {
    let value = signal(None::<DateRange>);
    let last = |label: &'static str, days: i32| {
        DateRangePreset::new(label, move || {
            let today = CalendarDate::today();
            DateRange::new(today.add_days(1 - days), today)
        })
    };
    kivact::ui::date_range_input(value)
        .label("Period")
        .presets(vec![
            last("Today", 1),
            last("Last 7 days", 7),
            last("Last 30 days", 30),
        ])
        .attach(range_button(value).style(style().width(240)))
}
// end example

// example: birth
fn birth() -> impl IntoView {
    let date = signal(None::<CalendarDate>);
    field(
        "Date of birth",
        kivact::ui::date_input(date)
            .label("Date of birth")
            .max(Some(CalendarDate::today()))
            .calendar(|calendar| calendar.caption(CalendarCaption::Dropdown))
            .attach(date_button(date)),
    )
    .style(style().width(176))
}
// end example

// example: input
fn input() -> impl IntoView {
    let date = signal(Some(CalendarDate::new(2026, 6, 1)));
    column((
        field(
            "Subscription Date",
            kivact::ui::date_input(date).label("Subscription Date"),
        ),
        basic::muted(move || match date.get() {
            Some(date) => format!("Starts on {date}"),
            None => "No date".to_owned(),
        }),
    ))
    .style(style().width(192).gap(8))
}
// end example

// example: time
fn time() -> impl IntoView {
    let date = signal(None::<CalendarDate>);
    let time = signal(Some(TimeOfDay {
        hour: 10,
        minute: 30,
        second: 0,
    }));
    row((
        field(
            "Date",
            kivact::ui::date_input(date)
                .label("Date")
                .attach(date_button(date)),
        )
        .style(style().width(160)),
        field(
            "Time",
            kivact::ui::time_input(time)
                .label("Time")
                .format(TimeStyle { seconds: true })
                .picker(false),
        )
        .style(style().width(128)),
    ))
    .style(style().gap(16))
}
// end example

// example: weekdays
fn weekdays() -> impl IntoView {
    let date = signal(None::<CalendarDate>);
    kivact::ui::date_input(date)
        .label("Meeting")
        .min(Some(CalendarDate::today()))
        .calendar(|calendar| {
            calendar
                .disabled_dates(|day| matches!(day.weekday(), Weekday::Saturday | Weekday::Sunday))
        })
        .attach(date_button(date).style(style().width(212)))
}
// end example

/// An outline button that shows the date in words, or "Pick a date".
fn date_button(date: Signal<Option<CalendarDate>>) -> kivact::ui::Button {
    let locale = kivact::i18n::use_locale();
    picker_button(memo(move || {
        date.get().map_or_else(
            || "Pick a date".to_owned(),
            |date| locale.get().format_date(date, DateStyle::Long),
        )
    }))
}

/// An outline button that shows the range, or "Pick a date".
fn range_button(range: Signal<Option<DateRange>>) -> kivact::ui::Button {
    let locale = kivact::i18n::use_locale();
    let words = move |date| locale.get().format_date(date, DateStyle::Medium);
    picker_button(memo(move || {
        range.get().map_or_else(
            || "Pick a date".to_owned(),
            |range| format!("{} - {}", words(range.start()), words(range.end())),
        )
    }))
}

fn picker_button(label: Value<String>) -> kivact::ui::Button {
    button(label)
        .variant(ButtonVariant::Outline)
        .icon(icon("calendar"))
        .style(
            style()
                .width(pct(100))
                .justify_content(Justify::Start)
                .font_weight(400),
        )
}
