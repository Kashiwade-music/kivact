//! Block sidebar-16: a header over both the sidebar and the page.

use super::parts::{divider, placeholder_page, trail};
use super::sidebar_parts::{app_areas, app_help, app_projects, team_row, user_menu};
use kivact::prelude::*;
use kivact::ui::{
    SidebarChevron, sidebar, sidebar_input, sidebar_menu, sidebar_provider, sidebar_trigger,
};
use kivact_ui_basic as basic;

// example: sidebar-16
pub(super) fn block() -> impl IntoView {
    sidebar_provider(signal(true), navigation, placeholder_page()).header(site_header())
}

fn navigation() -> impl IntoView {
    sidebar()
        .header(sidebar_menu(team_row("terminal")))
        .content((
            app_areas(SidebarChevron::Action),
            app_projects(),
            app_help(),
        ))
        .footer(user_menu())
}

fn site_header() -> impl IntoView {
    let search = sidebar_input(signal(String::new()))
        .label("Search")
        .placeholder("Type to search...")
        .icon(icon("search"));
    row((
        sidebar_trigger().style(style().size(32, 32)),
        divider(),
        row(trail(&["Build Your Application"], "Data Fetching"))
            .style(style().margin_left(8).flex_grow(1)),
        search.style(style().width(206)),
    ))
    .style(
        style()
            .flex_shrink(0)
            .height(57)
            .align_items(Align::Center)
            .gap(8)
            .padding_x(16)
            .border_bottom(1, basic::BORDER),
    )
}
// end example
