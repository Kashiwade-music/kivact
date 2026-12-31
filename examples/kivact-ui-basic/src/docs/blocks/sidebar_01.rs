//! Block sidebar-01: documentation in groups, with a version menu and a search field.

use super::parts::data_fetching;
use super::sidebar_parts::{DOCS, docs_rows, docs_search, version_switcher};
use kivact::prelude::*;
use kivact::ui::{sidebar, sidebar_group, sidebar_provider};

// example: sidebar-01
pub(super) fn block() -> impl IntoView {
    sidebar_provider(signal(true), navigation, data_fetching())
}

fn navigation() -> impl IntoView {
    let groups = DOCS
        .into_iter()
        .map(|(title, pages)| sidebar_group(title).content(docs_rows(pages)))
        .collect::<Vec<_>>();
    sidebar()
        .rail(true)
        .header((version_switcher(), docs_search()))
        .content(groups)
}
// end example
