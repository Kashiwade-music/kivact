//! Block sidebar-02: groups that open and close.

use super::parts::{page_header, placeholder_rows};
use super::sidebar_parts::{COMMUNITY, DOCS, docs_rows, docs_search, version_switcher};
use kivact::prelude::*;
use kivact::ui::{sidebar, sidebar_group, sidebar_provider};
use kivact_ui_basic as basic;

// example: sidebar-02
pub(super) fn block() -> impl IntoView {
    let page = column((
        page_header(&["Build Your Application"], "Data Fetching")
            .style(style().border_bottom(1, basic::BORDER)),
        placeholder_rows(),
    ));
    sidebar_provider(
        signal(true),
        navigation,
        page.style(style().height(pct(100))),
    )
}

fn navigation() -> impl IntoView {
    let groups = DOCS
        .into_iter()
        .chain([COMMUNITY])
        .map(|(title, pages)| {
            sidebar_group(title)
                .open(signal(true))
                .content(docs_rows(pages))
        })
        .collect::<Vec<_>>();
    sidebar()
        .rail(true)
        .header((version_switcher(), docs_search()))
        .content(groups)
}
// end example
