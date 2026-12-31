//! Role: Core calendar selection, typed date/time editing and touch wheel scenarios.
use kivact::i18n::{CalendarDate, CalendarMonth, DateRange, TimeOfDay};
use kivact::prelude::*;
use kivact::ui::{self, DatePresentation};
use kivact::view::PointerKind;
use kivact_public_api_tests::support::mount;
use std::time::Duration;
fn day(d: u8) -> CalendarDate {
    CalendarDate::new(2026, 10, d)
}
#[test]
fn calendar_selects_a_date_with_the_keyboard() {
    let (screen, value) = mount(|| {
        let value = signal(Some(day(14)));
        (
            value,
            ui::calendar(value)
                .month(signal(CalendarMonth::new(2026, 10)))
                .autofocus(true),
        )
    });
    screen
        .get_by_role(Role::GridCell, "2026-10-14")
        .press_key(Key::ArrowRight);
    screen.press_key(Key::Enter);
    assert_eq!(value.get_untracked(), Some(day(15)));
    assert!(
        screen
            .get_by_role(Role::GridCell, "2026-10-15")
            .is_selected()
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
#[test]
fn calendar_range_picks_start_then_end() {
    let (screen, value) = mount(|| {
        let value = signal(None::<DateRange>);
        (
            value,
            ui::calendar(value).default_month(CalendarMonth::new(2026, 10)),
        )
    });
    screen.get_by_role(Role::GridCell, "2026-10-20").click();
    screen.get_by_role(Role::GridCell, "2026-10-14").click();
    assert_eq!(
        value.get_untracked(),
        Some(DateRange::new(day(14), day(20)))
    );
    assert!(
        screen
            .get_by_role(Role::GridCell, "2026-10-17")
            .is_selected()
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
#[test]
fn date_input_parses_typed_text_and_opens_the_calendar() {
    let (screen, value) = mount(|| {
        let value = signal(None::<CalendarDate>);
        (
            value,
            ui::date_input(value)
                .label("Birthday")
                .presentation(DatePresentation::Desktop),
        )
    });
    let field = screen.get_by_role(Role::TextBox, "Birthday");
    field.click();
    field.type_text("2026-10-14");
    field.press_key(Key::Enter);
    assert_eq!(value.get_untracked(), Some(day(14)));
    screen.get_by_role(Role::Button, "Choose date").click();
    screen.get_by_role(Role::Grid, "2026-10");
    screen.get_by_role(Role::GridCell, "2026-10-20").click();
    assert_eq!(value.get_untracked(), Some(day(20)));
    assert!(screen.query_by_role(Role::Grid, "2026-10").is_none());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
#[test]
fn date_input_bottom_sheet_picks_with_the_wheel() {
    let (screen, value) = mount(|| {
        let value = signal(Some(day(14)));
        (
            value,
            ui::date_input(value)
                .label("Birthday")
                .presentation(DatePresentation::BottomSheet),
        )
    });
    screen.get_by_role(Role::Button, "Choose date").click();
    screen.advance(std::time::Duration::from_millis(600));
    screen.get_by_role(Role::Button, "October 2026").click();
    let wheel = screen.get_by_role(Role::SpinButton, "Month");
    wheel.press_key(Key::ArrowUp);
    wheel.press_key(Key::ArrowDown);
    screen.get_by_role(Role::Button, "Done").click();
    screen.get_by_role(Role::GridCell, "2026-10-15").click();
    screen.get_by_role(Role::Button, "Save").click();
    assert_eq!(value.get_untracked(), Some(day(15)));
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
#[test]
fn time_input_accepts_hours_and_minutes() {
    let (screen, value) = mount(|| {
        let value = signal(None::<TimeOfDay>);
        (
            value,
            ui::time_input(value)
                .label("Meeting")
                .presentation(DatePresentation::Desktop),
        )
    });
    let field = screen.get_by_role(Role::TextBox, "Meeting");
    field.click();
    field.type_text("13:45");
    field.press_key(Key::Enter);
    assert_eq!(
        value.get_untracked(),
        Some(TimeOfDay {
            hour: 13,
            minute: 45,
            second: 0
        })
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn date_fields_attach_to_existing_buttons_without_constructing_editors() {
    let (screen, (date, range, presses)) = mount(|| {
        let date = signal(None::<CalendarDate>);
        let range = signal(None::<DateRange>);
        let presses = signal(0usize);
        (
            (date, range, presses),
            column((
                ui::date_input(date)
                    .label("Date picker")
                    .presentation(DatePresentation::Desktop)
                    .calendar(|calendar| calendar.default_month(CalendarMonth::new(2026, 10)))
                    .attach(
                        button("Pick date")
                            .test_id("date-trigger")
                            .on_press(move || presses.update(|n| *n += 1)),
                    ),
                ui::date_range_input(range)
                    .label("Range picker")
                    .presentation(DatePresentation::Desktop)
                    .calendar(|calendar| calendar.default_month(CalendarMonth::new(2026, 10)))
                    .attach(button("Pick range")),
            )),
        )
    });
    assert!(screen.query_by_role(Role::TextBox, "Date picker").is_none());
    assert!(screen.query_by_role(Role::TextBox, "Start date").is_none());
    let trigger = screen.get_by_test_id("date-trigger");
    trigger.click();
    assert_eq!(presses.get_untracked(), 1);
    screen.get_by_role(Role::GridCell, "2026-10-14").click();
    assert_eq!(date.get_untracked(), Some(day(14)));
    assert!(screen.query_by_role(Role::GridCell, "2026-10-14").is_none());
    assert!(trigger.is_focused());
    screen.get_by_role(Role::Button, "Pick range").click();
    screen.get_by_role(Role::GridCell, "2026-10-12").click();
    screen.get_by_role(Role::GridCell, "2026-10-18").click();
    assert_eq!(
        range.get_untracked(),
        Some(DateRange::new(day(12), day(18)))
    );
    assert!(screen.query_by_role(Role::GridCell, "2026-10-12").is_none());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn date_range_input_keeps_invalid_order_as_a_draft() {
    let (screen, range) = mount(|| {
        let range = signal(Some(DateRange::new(day(10), day(20))));
        (
            range,
            ui::date_range_input(range)
                .label("Stay")
                .start_label("Check-in")
                .end_label("Check-out")
                .presentation(DatePresentation::Desktop),
        )
    });
    let start = screen.get_by_role(Role::TextBox, "Check-in");
    let end = screen.get_by_role(Role::TextBox, "Check-out");
    let select_all = kivact::view::Modifiers {
        ctrl: true,
        ..Default::default()
    };
    end.click();
    end.press_key_with(Key::Char('a'), select_all);
    end.type_text("2026-10-05");
    end.press_key(Key::Enter);
    let message = "The end date is before the start date";
    screen.get_by_role(Role::Status, message);
    assert!(start.is_invalid() && end.is_invalid());
    for field in [&start, &end] {
        assert!(
            field
                .described_by()
                .iter()
                .any(|description| description.name() == message)
        );
    }
    assert_eq!(
        range.get_untracked(),
        Some(DateRange::new(day(10), day(20)))
    );
    assert_eq!(end.value(), Some("2026-10-05".into()));
    end.press_key_with(Key::Char('a'), select_all);
    end.type_text("2026-10-25");
    end.press_key(Key::Enter);
    assert_eq!(
        range.get_untracked(),
        Some(DateRange::new(day(10), day(25)))
    );
    assert!(screen.query_by_role(Role::Status, message).is_none());
    assert!(!start.is_invalid() && !end.is_invalid());
    range.set(Some(DateRange::new(day(2), day(8))));
    screen.run_until_idle();
    assert_eq!(start.value(), Some("2026-10-02".into()));
    assert_eq!(end.value(), Some("2026-10-08".into()));
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn the_status_names_the_shown_month_and_follows_navigation() {
    let (screen, month) = mount(|| {
        let month = signal(CalendarMonth::new(2026, 10));
        (month, ui::calendar(signal(Some(day(14)))).month(month))
    });
    assert!(
        screen
            .query_by_role(Role::Status, "Showing October 2026")
            .is_some()
    );
    screen.get_by_role(Role::Button, "Next month").click();
    assert_eq!(month.get_untracked(), CalendarMonth::new(2026, 11));
    assert!(
        screen
            .query_by_role(Role::Status, "Showing November 2026")
            .is_some()
    );
    month.set(CalendarMonth::new(2027, 1));
    screen.run_until_idle();
    assert!(
        screen
            .query_by_role(Role::Status, "Showing January 2027")
            .is_some()
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_touch_swipe_turns_the_month_within_the_bounds_without_selecting_the_contact_day() {
    let start = CalendarDate::new(2026, 10, 14);
    let bound = CalendarDate::new(2026, 11, 30);
    let (screen, selected) = mount(move || {
        let selected = signal(Some(start));
        (
            selected,
            kivact::ui::calendar(selected)
                .min(Some(start))
                .max(Some(bound)),
        )
    });
    let swipe = |name: &str| {
        let bounds = screen
            .get_by_role(Role::GridCell, name)
            .accessibility_bounds()
            .unwrap();
        let (x, y) = (
            bounds.x + bounds.width / 2.0,
            bounds.y + bounds.height / 2.0,
        );
        let finger = screen.contact_down(PointerKind::Touch, x, y);
        screen.contact_move(finger, x - 48.0, y + 24.0);
        screen.contact_up(finger);
        screen.advance(Duration::from_millis(500));
    };
    swipe("2026-10-20");
    assert_eq!(
        selected.get_untracked(),
        Some(start),
        "the contact day is not selected"
    );
    swipe("2026-11-20");
    assert!(
        screen.query_by_role(Role::GridCell, "2026-12-15").is_none(),
        "the bound stops the swipe"
    );
    screen.get_by_role(Role::GridCell, "2026-11-15").tap();
    assert_eq!(
        selected.get_untracked(),
        Some(CalendarDate::new(2026, 11, 15))
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_calendar_of_several_days_adds_and_removes_each_day() {
    let (screen, value) = mount(|| {
        let value = signal(vec![day(14)]);
        (
            value,
            ui::calendar(value).default_month(CalendarMonth::new(2026, 10)),
        )
    });
    screen.get_by_role(Role::GridCell, "2026-10-12").click();
    assert_eq!(value.with_untracked(Vec::len), 2);
    screen.get_by_role(Role::GridCell, "2026-10-14").click();
    assert_eq!(value.get_untracked(), [day(12)]);
    assert!(
        !screen
            .get_by_role(Role::GridCell, "2026-10-14")
            .is_selected()
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_calendar_stops_at_the_months_of_its_bounds_and_can_number_the_weeks() {
    let (screen, numbered) = mount(|| {
        let numbered = signal(false);
        (
            numbered,
            ui::calendar(signal(None::<CalendarDate>))
                .default_month(CalendarMonth::new(2026, 10))
                .week_start(kivact::i18n::Weekday::Monday)
                .show_week_numbers(numbered)
                .min(Some(day(5)))
                .max(Some(CalendarDate::new(2026, 11, 20))),
        )
    });
    let previous = screen.get_by_role(Role::Button, "Previous month");
    let next = screen.get_by_role(Role::Button, "Next month");
    assert!(previous.is_disabled() && !next.is_disabled());
    next.focus();
    next.press_key(Key::Enter);
    screen.run_until_idle();
    assert!(!previous.is_disabled() && next.is_disabled());
    previous.focus();
    previous.press_key(Key::Enter);
    screen.run_until_idle();
    assert!(
        previous.is_disabled(),
        "the same button turned the month back"
    );
    next.click();
    screen.run_until_idle();
    // The week of Monday 2 November 2026 is ISO week 45.
    assert!(screen.query_by_text("45").is_none());
    numbered.set(true);
    screen.run_until_idle();
    screen.get_by_text("45");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_time_input_without_a_picker_is_only_a_text_field() {
    let (screen, ()) = mount(|| {
        let time = signal(None::<TimeOfDay>);
        ((), ui::time_input(time).label("Meeting").picker(false))
    });
    screen.get_by_role(Role::TextBox, "Meeting");
    assert!(screen.query_by_role(Role::Button, "Choose time").is_none());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn the_note_under_a_day_is_shown_and_describes_the_day() {
    let (screen, ()) = mount(|| {
        let calendar = ui::calendar(signal(None::<CalendarDate>))
            .default_month(CalendarMonth::new(2026, 10))
            .day_note(|date: CalendarDate| (date == day(14)).then(|| "$120".to_owned()));
        ((), calendar)
    });
    assert!(screen.query_by_text("$120").is_some());
    let description = |name: &str| screen.get_by_role(Role::GridCell, name).description();
    assert_eq!(description("2026-10-14"), "$120");
    assert_eq!(description("2026-10-15"), "");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_caption_can_offer_only_the_month_or_only_the_year() {
    use kivact::ui::CalendarCaption::{Dropdown, DropdownMonths, DropdownYears};
    for (caption, month, year) in [
        (Dropdown, true, true),
        (DropdownMonths, true, false),
        (DropdownYears, false, true),
    ] {
        let (screen, shown) = mount(move || {
            let shown = signal(CalendarMonth::new(2026, 10));
            let calendar = ui::calendar(signal(None::<CalendarDate>))
                .month(shown)
                .today(day(14))
                .caption(caption);
            (shown, calendar)
        });
        let select = |name: &str| screen.query_by_role(Role::ComboBox, name);
        assert_eq!(select("Month").is_some(), month, "{caption:?}");
        assert_eq!(select("Year").is_some(), year, "{caption:?}");
        assert_eq!(screen.query_by_text("October").is_some(), !month);
        if let Some(months) = select("Month") {
            months.click();
            screen.get_by_role(Role::Option, "Mar").click();
            assert_eq!(shown.get_untracked(), CalendarMonth::new(2026, 3));
        }
        assert!(screen.errors().is_empty(), "{:?}", screen.errors());
    }
}
