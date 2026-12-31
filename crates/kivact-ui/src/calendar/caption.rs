//! Role: Locale-backed month names and calendar caption controls.
use super::state::Shared;
use crate::calendar::CalendarCaption;
use crate::calendar::look::CalendarCaptionSelect;
use kivact_core::i18n::{CalendarMonth, NameWidth, Weekday, message, use_locale};
use kivact_core::state::{Value, binding, memo};
use kivact_core::style::{Align, style};
use kivact_core::view::{Element, IntoView, View, row, text};
use kivact_interaction::ListItem;
use std::rc::Rc;

pub(super) struct Names {
    pub(super) previous: Value<String>,
    pub(super) next: Value<String>,
}
impl Names {
    pub(super) fn new() -> Self {
        Self {
            previous: message("calendar.previous", "Previous month"),
            next: message("calendar.next", "Next month"),
        }
    }
    pub(super) fn weekday(&self, day: Weekday) -> Value<String> {
        let locale = use_locale();
        memo(move || locale.get().weekday_name(day, NameWidth::Compact))
    }
}
/// The title of one month: a text, or the selects its caption asks for.
pub(super) fn title(shared: &Rc<Shared>, index: usize, month: Value<CalendarMonth>) -> View {
    let locale = use_locale();
    let caption = shared.caption;
    let name = move |width| locale.get().month_name(month.get().month(), width);
    if caption == CalendarCaption::Label {
        let custom = shared.month_title.clone();
        return text(move || match &custom {
            Some(title) => title(month.get().first_day()),
            None => format!("{} {}", name(NameWidth::Long), month.get().year()),
        })
        .into_view();
    }
    let paging = Paging {
        shared: shared.clone(),
        shift: index as i32,
        month,
    };
    let months = if caption.selects_month() {
        paging.month_select().into_view()
    } else {
        text(move || name(NameWidth::Long)).into_view()
    };
    let years = if caption.selects_year() {
        paging.year_select().into_view()
    } else {
        text(move || month.get().year().to_string()).into_view()
    };
    row((months, years))
        .style(style().align_items(Align::Center).gap(6))
        .into_view()
}

/// The selects of one shown month, which page the whole calendar.
struct Paging {
    shared: Rc<Shared>,
    /// How many months this one is after the calendar's first.
    shift: i32,
    month: Value<CalendarMonth>,
}

impl Paging {
    /// Page so that this month becomes the one `change` makes of it. A year cut
    /// short by a bound shows its last allowed month.
    fn go_to<T: 'static>(
        &self,
        change: impl Fn(CalendarMonth, T) -> CalendarMonth + 'static,
    ) -> impl Fn(Option<T>) + 'static {
        let (base, bounds, shift) = (self.shared.month, self.shared.bounds, self.shift);
        move |next| {
            let Some(next) = next else { return };
            let month = change(base.get_untracked().add_months(shift), next);
            let bounds = bounds.get_untracked();
            let month = bounds.first.map_or(month, |first| month.max(first));
            let month = bounds.last.map_or(month, |last| month.min(last));
            base.set(month.add_months(-shift));
        }
    }

    fn month_select(&self) -> impl IntoView {
        let (locale, month) = (use_locale(), self.month);
        let months = move || {
            let name = |month| locale.get().month_name(month, NameWidth::Short);
            (1u8..=12)
                .map(|month| ListItem::new(month, name(month)))
                .collect::<Vec<_>>()
        };
        let selected = binding(
            move || Some(month.get().month()),
            self.go_to(|at, month| CalendarMonth::new(at.year(), month)),
        );
        crate::select(months, selected)
            .label(message("calendar.month", "Month"))
            .variant(CalendarCaptionSelect)
    }

    fn year_select(&self) -> impl IntoView {
        let (month, bounds) = (self.month, self.shared.bounds);
        let years = move || {
            let (bounds, year) = (bounds.get(), month.get().year());
            let first = bounds.first.map_or(year, CalendarMonth::year);
            let last = bounds.last.map_or(year, CalendarMonth::year);
            (first.min(year)..=last.max(year))
                .map(|year| ListItem::new(year, year.to_string()))
                .collect::<Vec<_>>()
        };
        let selected = binding(
            move || Some(month.get().year()),
            self.go_to(|at, year| CalendarMonth::new(year, at.month())),
        );
        crate::select(years, selected)
            .label(message("calendar.year", "Year"))
            .variant(CalendarCaptionSelect)
    }
}
