//! Block sidebar-08: an inset page beside a sidebar with secondary links.

use super::parts::data_fetching_plain;
use super::sidebar_parts::{app_areas, app_help, app_projects, team_row, user_menu};
use kivact::prelude::*;
use kivact::ui::{SidebarChevron, SidebarVariant, sidebar, sidebar_menu, sidebar_provider};

// example: sidebar-08
pub(super) fn block() -> impl IntoView {
    sidebar_provider(signal(true), navigation, data_fetching_plain()).variant(SidebarVariant::Inset)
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
// end example
