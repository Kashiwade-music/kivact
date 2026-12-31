//! Block sidebar-07: a sidebar that closes to a column of icons.

use super::parts::data_fetching_plain;
use super::sidebar_parts::{app_areas, app_projects, team_row, user_menu};
use kivact::prelude::*;
use kivact::ui::{SidebarChevron, SidebarCollapsible, sidebar, sidebar_menu, sidebar_provider};

// example: sidebar-07
pub(super) fn block() -> impl IntoView {
    sidebar_provider(signal(true), navigation, data_fetching_plain())
        .collapsible(SidebarCollapsible::Icon)
}

fn navigation() -> impl IntoView {
    sidebar()
        .rail(true)
        .header(team_switcher())
        .content((app_areas(SidebarChevron::End), app_projects()))
        .footer(user_menu())
}

fn team_switcher() -> impl IntoView {
    let teams = vec![
        MenuEntry::heading("Teams"),
        MenuEntry::item("acme", "Acme Inc").with_icon("gallery-vertical-end"),
        MenuEntry::item("corp", "Acme Corp.").with_icon("audio-lines"),
        MenuEntry::item("evil", "Evil Corp.").with_icon("terminal"),
        MenuEntry::separator(),
        MenuEntry::item("add", "Add team").with_icon("plus"),
    ];
    sidebar_menu(
        team_row("gallery-vertical-end")
            .end(icon("chevrons-up-down"))
            .menu(menu("Teams", teams)),
    )
}
// end example
