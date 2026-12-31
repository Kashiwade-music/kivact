//! Block sidebar-06: rows that open menus beside the sidebar, over a sign-up card.

use super::parts::data_fetching;
use super::sidebar_parts::{DOCS, Section, docs_brand};
use kivact::prelude::*;
use kivact::ui::{
    sidebar, sidebar_group, sidebar_input, sidebar_menu, sidebar_menu_button, sidebar_provider,
};
use kivact::view::Placement;
use kivact_ui_basic as basic;

// example: sidebar-06
pub(super) fn block() -> impl IntoView {
    sidebar_provider(signal(true), navigation, data_fetching())
}

fn navigation() -> impl IntoView {
    let rows = DOCS.into_iter().map(section).collect::<Vec<_>>();
    sidebar()
        .rail(true)
        .header(sidebar_menu(docs_brand("v1.0.0")))
        .content(
            sidebar_group("Documentation")
                .hide_label(true)
                .content(sidebar_menu(rows)),
        )
        .footer(column(newsletter()).style(style().padding(4)))
}

/// A section's row: it opens a menu of the section's pages.
fn section((title, pages): Section) -> impl IntoView {
    let entries = pages
        .iter()
        .map(|&page| MenuEntry::item(page, page))
        .collect::<Vec<_>>();
    sidebar_menu_button(title)
        .end(icon("ellipsis"))
        .menu(menu(title, entries).placement(Placement::End))
}

fn newsletter() -> impl IntoView {
    let form = column((
        sidebar_input(signal(String::new()))
            .label("Email")
            .placeholder("Email"),
        button("Subscribe").style(
            style()
                .background(basic::SIDEBAR_PRIMARY)
                .color(basic::SIDEBAR_PRIMARY_FOREGROUND),
        ),
    ))
    .style(style().gap(10));
    kivact::ui::card(form)
        .header(
            basic::card_header("Subscribe to our newsletter")
                .description("Opt-in to receive updates and news about the sidebar."),
        )
        .style(style().gap(8))
}
// end example
