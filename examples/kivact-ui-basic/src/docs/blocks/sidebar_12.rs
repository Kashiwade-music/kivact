//! Block sidebar-12: a month and lists of calendars.

use super::calendar_parts::{calendars, date_picker, new_calendar};
use super::parts::{page_header, placeholder};
use super::sidebar_parts::user_menu;
use kivact::prelude::*;
use kivact::style::Track;
use kivact::ui::{sidebar, sidebar_provider};
use kivact_ui_basic as basic;

// example: sidebar-12
pub(super) fn block() -> impl IntoView {
    let days = (0..20)
        .map(|_| placeholder(14.0).style(style().aspect_ratio(1.0)))
        .collect::<Vec<_>>();
    let month = grid(days).style(
        style()
            .grid_template_columns(Track::repeat(5, Track::fr(1)))
            .gap(16)
            .padding(16),
    );
    let page = column((
        page_header(&[], "October 2024").style(style().border_bottom(1, basic::BORDER)),
        scroll(month).style(style().flex_grow(1).min_height(0)),
    ));
    sidebar_provider(
        signal(true),
        navigation,
        page.style(style().height(pct(100))),
    )
}

fn navigation() -> impl IntoView {
    sidebar()
        .rail(true)
        .header(user_menu())
        .header_divider(true)
        .content((date_picker(), calendars(6.0)))
        .footer(new_calendar())
}
// end example
