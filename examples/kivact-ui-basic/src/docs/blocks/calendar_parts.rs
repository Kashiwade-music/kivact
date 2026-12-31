//! The parts of the calendar blocks: the month, the lists of calendars and the last row.

use kivact::i18n::CalendarDate;
use kivact::prelude::*;
use kivact::ui::{
    CalendarCaption, sidebar_group, sidebar_menu, sidebar_menu_button, sidebar_separator,
};
use kivact_ui_basic as basic;

/// The calendars, by group.
const CALENDARS: [(&str, &[&str]); 3] = [
    ("My Calendars", &["Personal", "Work", "Family"]),
    ("Favorites", &["Holidays", "Birthdays"]),
    ("Other", &["Travel", "Reminders", "Deadlines"]),
];

/// The month, with a day chosen; its days are larger than the kit's.
pub(crate) fn date_picker() -> impl IntoView {
    let outer = use_theme();
    let theme = memo(move || {
        outer
            .get()
            .set(&kivact::ui::theme::calendar::CELL_SIZE_VAR, 33.6)
    });
    sidebar_group("Date")
        .hide_label(true)
        .style(style().padding_x(0))
        .content(provide_theme(theme, || {
            kivact::ui::calendar(signal(Some(CalendarDate::new(2026, 12, 12))))
                .caption(CalendarCaption::Dropdown)
                .style(style().background(Color::TRANSPARENT))
        }))
}

/// The groups of calendars; the first is open. `radius` rounds the marks.
pub(crate) fn calendars(radius: f64) -> impl IntoView {
    let line = || sidebar_separator().style(style().margin_x(0));
    let groups = CALENDARS
        .into_iter()
        .enumerate()
        .map(|(at, (group, names))| {
            let rows = names
                .iter()
                .enumerate()
                .map(|(row, &name)| calendar_row(name, signal(row < 2), radius))
                .collect::<Vec<_>>();
            let group = sidebar_group(group)
                .open(signal(at == 0))
                .content(sidebar_menu(rows));
            (group, line())
        })
        .collect::<Vec<_>>();
    (line(), groups)
}

/// A calendar's row: a press shows or hides the calendar.
fn calendar_row(name: &'static str, shown: Signal<bool>, radius: f64) -> impl IntoView {
    let mark = column(show(shown, || icon("check").style(style().size(12, 12)))).style(move || {
        let (fill, line) = if shown.get() {
            (basic::SIDEBAR_PRIMARY, basic::SIDEBAR_PRIMARY)
        } else {
            (Color::TRANSPARENT, basic::SIDEBAR_BORDER)
        };
        style()
            .size(16, 16)
            .align_items(Align::Center)
            .justify_content(Justify::Center)
            .border(1, line)
            .border_radius(radius)
            .background(fill)
            .color(basic::SIDEBAR_PRIMARY_FOREGROUND)
    });
    sidebar_menu_button(name)
        .icon(mark)
        .on_press(move || shown.set(!shown.get_untracked()))
}

/// The row that adds a calendar.
pub(crate) fn new_calendar() -> impl IntoView {
    sidebar_menu(sidebar_menu_button("New Calendar").icon(icon("plus")))
}
