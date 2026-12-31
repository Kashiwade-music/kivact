//! Catalog page of Calendar: one day, several days, ranges and the dates in fields.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::i18n::{
    CalendarDate, CalendarMonth, DateRange, DateStyle, Locale, TimeOfDay, TimeStyle, Weekday,
};
use kivact::prelude::*;
use kivact::style::TextDecorationLine;
use kivact::ui::{CalendarCaption, DialogKind, dialog_close};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    let page = Page::new("calendar", "Calendar", "Components", include_str!("calendar.rs"))
        .description("Month grids for choosing a day, several days or a range. It is the standard kivact::ui::calendar in the Lyra look.")
        .usage("use kivact::prelude::*;\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill);
    in_popups(choosing(page))
}

/// Single days, several days, ranges and what a day shows.
fn choosing(page: Page) -> Page {
    page
        .example(Example::new(
            "single",
            "Single",
            "A signal of Option<CalendarDate> chooses one day. CalendarCaption::Dropdown puts a month and a year select in the caption, DropdownMonths or DropdownYears only one of them.",
            single,
        ).centered())
        .example(Example::new(
            "multiple",
            "Multiple",
            "A signal of Vec<CalendarDate> chooses several days: a press adds a day or takes it away.",
            multiple,
        ).centered())
        .example(Example::new(
            "week-numbers",
            "Week Numbers",
            "show_week_numbers(true) numbers the weeks of the year.",
            week_numbers,
        ).centered())
        .example(Example::new(
            "booked",
            "Booked Dates",
            "disabled_dates says which days cannot be chosen, and day_style styles a day.",
            booked,
        ).centered())
        .example(Example::new(
            "range",
            "Range",
            "A signal of Option<DateRange> chooses a range with two presses. number_of_months shows months side by side, and max is the last day that can be chosen.",
            range,
        ).centered().wide())
        .example(Example::new(
            "range-months",
            "Range Multiple Months",
            "Names, the first day of the week and the digits follow the locale around the calendar.",
            range_months,
        ).centered().wide())
        .example(Example::new(
            "time",
            "With Time",
            "time_input(..).picker(false) is only the text field, here in an input group.",
            with_time,
        ).centered())
        .example(Example::new(
            "presets",
            "With Presets",
            "month is the signal of the shown month, so that a button can move it. fixed_weeks(true) always shows six weeks.",
            presets,
        ).centered())
}

/// Bounds, weeks and calendars that a button opens.
fn in_popups(page: Page) -> Page {
    page.example(Example::new(
        "custom-days",
        "Custom Days",
        "day_note writes a text under a day, and cell_size makes room for it.",
        custom_days,
    ).centered())
    .example(Example::new(
        "picker",
        "Date Picker Simple",
        "date_input(..).attach(button) opens the calendar from a button of your own.",
        picker,
    ).centered())
    .example(Example::new(
        "picker-dropdowns",
        "Date Picker with Dropdowns",
        "A popover can hold more than the calendar. flush(true) makes it as wide as its content.",
        picker_dropdowns,
    ).centered())
    .example(Example::new(
        "picker-range",
        "Date Picker Range",
        "date_range_input(..).attach(button) shows two months and closes on the second press.",
        picker_range,
    ).centered())
    .example(Example::new(
        "card",
        "In Card",
        "gap(0.0) lets the calendar fill the card.",
        in_card,
    ).centered())
    .example(Example::new(
        "popover",
        "In Popover",
        "A calendar in a popover that stays open while days are chosen.",
        in_popover,
    ))
    .example(Example::new(
        "limits",
        "Limits",
        "min_span and max_span bound the days of a range, and week_start sets the first column.",
        limits,
    ).centered())
}

// example: single
fn single() -> impl IntoView {
    let today = CalendarDate::today();
    let date = signal(Some(CalendarDate::new(today.year(), today.month(), 12)));
    flush_card(kivact::ui::calendar(date).caption(CalendarCaption::Dropdown))
}
// end example

// example: multiple
fn multiple() -> impl IntoView {
    flush_card(kivact::ui::calendar(signal(Vec::<CalendarDate>::new())))
}
// end example

// example: week-numbers
fn week_numbers() -> impl IntoView {
    let date = signal(Some(CalendarDate::new(this_year(), 2, 3)));
    flush_card(kivact::ui::calendar(date).show_week_numbers(true))
}
// end example

// example: booked
fn booked() -> impl IntoView {
    let date = signal(Some(CalendarDate::new(this_year(), 2, 3)));
    let first = CalendarDate::new(this_year(), 2, 12);
    let booked = DateRange::new(first, first.add_days(14));
    flush_card(
        kivact::ui::calendar(date)
            .disabled_dates(move |day| booked.contains(day))
            .day_style(move |day| {
                if booked.contains(day) {
                    style().text_decoration(TextDecorationLine::LINE_THROUGH)
                } else {
                    style()
                }
            }),
    )
}
// end example

// example: range
fn range() -> impl IntoView {
    let start = CalendarDate::new(this_year(), 1, 12);
    let value = signal(Some(DateRange::new(start, start.add_days(30))));
    flush_card(
        kivact::ui::calendar(value)
            .number_of_months(2)
            .max(Some(CalendarDate::today())),
    )
}
// end example

// example: range-months
fn range_months() -> impl IntoView {
    let start = CalendarDate::new(this_year(), 4, 12);
    let value = signal(Some(DateRange::new(start, start.add_days(60))));
    kivact::i18n::provide_locale(Locale::new("es"), move || {
        flush_card(
            kivact::ui::calendar(value)
                .number_of_months(3)
                .fixed_weeks(true),
        )
    })
}
// end example

// example: time
fn with_time() -> impl IntoView {
    let today = CalendarDate::today();
    let date = signal(Some(CalendarDate::new(today.year(), today.month(), 12)));
    let from = signal(Some(at(10, 30)));
    let to = signal(Some(at(12, 30)));
    kivact::ui::card(kivact::ui::calendar(date).style(style().padding(0)))
        .variant(basic::CardSize::Sm)
        .footer(
            basic::field_group((time_field("Start Time", from), time_field("End Time", to)))
                .style(style().width(pct(100))),
        )
}

fn at(hour: u8, minute: u8) -> TimeOfDay {
    TimeOfDay {
        hour,
        minute,
        second: 0,
    }
}

fn time_field(label: &'static str, time: Signal<Option<TimeOfDay>>) -> impl IntoView {
    field(
        label,
        kivact::ui::input_group(
            kivact::ui::time_input(time)
                .label(label)
                .format(TimeStyle { seconds: true })
                .picker(false),
        )
        .label(label)
        .start(icon("clock-2")),
    )
}
// end example

// example: presets
fn presets() -> impl IntoView {
    let today = CalendarDate::today();
    let date = signal(Some(CalendarDate::new(today.year(), 2, 12)));
    let month = signal(today.month_of());
    let preset = move |label: &'static str, days: i32| {
        button(label)
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Small)
            .on_press(move || {
                let day = CalendarDate::today().add_days(days);
                date.set(Some(day));
                month.set(day.month_of());
            })
            .style(style().flex_grow(1).flex_basis(0).min_width(80))
    };
    let buttons = row((
        preset("Today", 0),
        preset("Tomorrow", 1),
        preset("In 3 days", 3),
        preset("In a week", 7),
        preset("In 2 weeks", 14),
    ))
    .style(style().flex_wrap(true).gap(8).width(pct(100)));
    kivact::ui::card(
        kivact::ui::calendar(date)
            .month(month)
            .fixed_weeks(true)
            .cell_size(38.0)
            .style(style().padding(0)),
    )
    .variant(basic::CardSize::Sm)
    .footer(buttons)
    .style(style().width(300))
}
// end example

// example: custom-days
fn custom_days() -> impl IntoView {
    let start = CalendarDate::new(this_year(), 12, 8);
    let value = signal(Some(DateRange::new(start, start.add_days(10))));
    flush_card(
        kivact::ui::calendar(value)
            .caption(CalendarCaption::Dropdown)
            .cell_size(48.0)
            .day_note(|day: CalendarDate| {
                let is_weekend = matches!(day.weekday(), Weekday::Saturday | Weekday::Sunday);
                Some(if is_weekend { "$120" } else { "$100" }.to_owned())
            }),
    )
}
// end example

// example: picker
fn picker() -> impl IntoView {
    let date = signal(None::<CalendarDate>);
    field(
        "Date",
        kivact::ui::date_input(date)
            .label("Date")
            .attach(picker_button(long_date(date)).icon(icon("calendar"))),
    )
    .style(style().width(288))
}
// end example

// example: picker-dropdowns
fn picker_dropdowns() -> impl IntoView {
    let date = signal(None::<CalendarDate>);
    field("Date", row(calendar_popover(date))).style(style().width(288))
}

/// A button with the date that opens a calendar with a Done button.
fn calendar_popover(date: Signal<Option<CalendarDate>>) -> impl IntoView {
    let calendar = move || {
        column((
            kivact::ui::calendar(date).caption(CalendarCaption::Dropdown),
            row(dialog_close("Done")
                .size(ControlSize::Small)
                .style(style().flex_grow(1)))
            .style(style().padding(8).border_top(1, basic::BORDER)),
        ))
    };
    let trigger = picker_button(long_date(date))
        .end(icon("chevron-down"))
        .style(style().justify_content(Justify::SpaceBetween));
    dialog("Date", signal(false))
        .kind(DialogKind::Popover)
        .flush(true)
        .hide_title(true)
        .content(calendar)
        .attach(trigger)
}
// end example

// example: picker-range
fn picker_range() -> impl IntoView {
    let start = CalendarDate::new(this_year(), 1, 20);
    let value = signal(Some(DateRange::new(start, start.add_days(20))));
    let label = memo(move || match value.get() {
        Some(range) => format!(
            "{} - {}",
            short_date(range.start()),
            short_date(range.end())
        ),
        None => "Pick a date".to_owned(),
    });
    field(
        "Date Picker Range",
        kivact::ui::date_range_input(value)
            .label("Date Picker Range")
            .attach(picker_button(label).icon(icon("calendar"))),
    )
    .style(style().width(288))
}

/// "Jan 09, 2026".
fn short_date(date: CalendarDate) -> String {
    let month = kivact::i18n::use_locale()
        .get()
        .month_name(date.month(), kivact::i18n::NameWidth::Short);
    format!("{month} {:02}, {}", date.day(), date.year())
}
// end example

// example: card
fn in_card() -> impl IntoView {
    kivact::ui::card(kivact::ui::calendar(signal(None::<CalendarDate>))).gap(0.0)
}
// end example

// example: popover
fn in_popover() -> impl IntoView {
    let date = signal(None::<CalendarDate>);
    let trigger = button("Open Calendar")
        .variant(ButtonVariant::Outline)
        .icon(icon("calendar"))
        .style(style().font_weight(400));
    row(dialog("Calendar", signal(false))
        .kind(DialogKind::Popover)
        .flush(true)
        .hide_title(true)
        .content(move || kivact::ui::calendar(date))
        .attach(trigger))
}
// end example

// example: limits
fn limits() -> impl IntoView {
    let start = CalendarMonth::new(this_year(), 10).first_day();
    let stay = signal(Some(DateRange::new(start.add_days(4), start.add_days(8))));
    flush_card(
        kivact::ui::calendar(stay)
            .week_start(Weekday::Monday)
            .min_span(2)
            .max_span(Some(14)),
    )
}
// end example

/// A calendar in a card that has no spacing of its own.
fn flush_card(calendar: impl IntoView) -> impl IntoView {
    kivact::ui::card(calendar).gap(0.0)
}

fn this_year() -> i32 {
    CalendarDate::today().year()
}

/// The button of a date picker: `justify-start px-2.5 font-normal`.
fn picker_button(label: Value<String>) -> kivact::ui::Button {
    button(label).variant(ButtonVariant::Outline).style(
        style()
            .width(pct(100))
            .justify_content(Justify::Start)
            .font_weight(400),
    )
}

/// The date in words, or "Pick a date".
fn long_date(date: Signal<Option<CalendarDate>>) -> Value<String> {
    let locale = kivact::i18n::use_locale();
    memo(move || {
        date.get().map_or_else(
            || "Pick a date".to_owned(),
            |date| locale.get().format_date(date, DateStyle::Long),
        )
    })
}
