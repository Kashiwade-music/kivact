//! Block sidebar-03: one menu with the pages of each section under its row.

use super::parts::data_fetching;
use super::sidebar_parts::{docs_brand, docs_tree};
use kivact::prelude::*;
use kivact::ui::{sidebar, sidebar_group, sidebar_menu, sidebar_provider};

// example: sidebar-03
pub(super) fn block() -> impl IntoView {
    sidebar_provider(signal(true), navigation, data_fetching())
}

fn navigation() -> impl IntoView {
    sidebar()
        .rail(true)
        .header(sidebar_menu(docs_brand("v1.0.0")))
        .content(
            sidebar_group("Documentation")
                .hide_label(true)
                .content(docs_tree()),
        )
}
// end example
