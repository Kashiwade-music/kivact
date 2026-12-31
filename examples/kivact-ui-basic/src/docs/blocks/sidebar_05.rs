//! Block sidebar-05: lists that open under a row with a plus.

use super::parts::data_fetching;
use super::sidebar_parts::{COMMUNITY, DOCS, Section, docs_brand, docs_links, docs_search};
use kivact::prelude::*;
use kivact::style::Icon;
use kivact::ui::{sidebar, sidebar_group, sidebar_menu, sidebar_menu_button, sidebar_provider};

// example: sidebar-05
pub(super) fn block() -> impl IntoView {
    sidebar_provider(signal(true), navigation, data_fetching())
}

fn navigation() -> impl IntoView {
    let rows = DOCS
        .into_iter()
        .chain([COMMUNITY])
        .map(section)
        .collect::<Vec<_>>();
    sidebar()
        .rail(true)
        .header((sidebar_menu(docs_brand("v1.0.0")), docs_search()))
        .content(
            sidebar_group("Documentation")
                .hide_label(true)
                .content(sidebar_menu(rows)),
        )
}

/// A section's row: a plus while its list is shut, a minus while it is open.
fn section((title, pages): Section) -> impl IntoView {
    let open = signal(title == "Build Your Application");
    sidebar_menu_button(title)
        .end(icon(move || {
            Icon::named(if open.get() { "minus" } else { "plus" })
        }))
        .open(open)
        .sub(docs_links(pages))
}
// end example
