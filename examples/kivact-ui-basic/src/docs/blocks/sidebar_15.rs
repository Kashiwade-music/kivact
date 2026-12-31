//! Block sidebar-15: a sidebar on each side of the page.

use super::calendar_parts::{calendars, date_picker, new_calendar};
use super::parts::{divider, placeholder, trail};
use super::sidebar_parts::user_menu;
use super::workspace_parts::{favorites, links, places, team_switcher, workspaces};
use kivact::prelude::*;
use kivact::ui::{sidebar, sidebar_provider, sidebar_trigger};
use kivact_ui_basic as basic;

// example: sidebar-15
pub(super) fn block() -> impl IntoView {
    let page = row((main_page(), schedule())).style(style().height(pct(100)));
    sidebar_provider(signal(true), navigation, page)
}

fn navigation() -> impl IntoView {
    sidebar()
        .rail(true)
        .bordered(false)
        .header((team_switcher(), places()))
        .content((favorites(), workspaces(), links()))
}

fn main_page() -> impl IntoView {
    let bar = row((
        sidebar_trigger(),
        divider(),
        row(trail(&[], "Project Management & Task Tracking")).style(style().margin_left(8)),
    ));
    let block = |height: f64| {
        placeholder(14.0).style(
            style()
                .height(height)
                .flex_shrink(0)
                .width(pct(100))
                .max_width(768),
        )
    };
    let content = column((block(96.0), block(800.0)))
        .style(style().align_items(Align::Center).gap(16).padding(16));
    column((
        bar.style(
            style()
                .height(56)
                .flex_shrink(0)
                .align_items(Align::Center)
                .gap(8)
                .padding_x(12),
        ),
        scroll(content).style(style().flex_grow(1).min_height(0)),
    ))
    .style(style().flex_grow(1).flex_basis(0).min_width(0))
}

/// The second sidebar: within the page it is a column that stays open.
fn schedule() -> impl IntoView {
    sidebar()
        .header(user_menu())
        .header_divider(true)
        .content((date_picker(), calendars(2.0)))
        .footer(new_calendar())
        .style(style().border_left(1, basic::SIDEBAR_BORDER))
}
// end example
