//! Block sidebar-14: a table of contents on the right.

use super::parts::{header_bar, placeholder_page, trail};
use super::sidebar_parts::docs_tree;
use kivact::prelude::*;
use kivact::ui::{SidebarSide, sidebar, sidebar_group, sidebar_provider, sidebar_trigger};
use kivact_ui_basic as basic;

// example: sidebar-14
pub(super) fn block() -> impl IntoView {
    let header = header_bar((
        row(trail(&["Build Your Application"], "Data Fetching")).style(style().flex_grow(1)),
        sidebar_trigger().style(style().margin_right(-4).rotate(180)),
    ));
    let page = column((
        header.style(style().border_bottom(1, basic::BORDER)),
        placeholder_page(),
    ));
    sidebar_provider(signal(true), navigation, page.style(style().flex_grow(1)))
        .side(SidebarSide::Right)
}

fn navigation() -> impl IntoView {
    sidebar()
        .rail(true)
        .content(sidebar_group("Table of Contents").content(docs_tree()))
}
// end example
