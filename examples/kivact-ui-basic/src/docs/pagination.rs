//! Catalog page of Pagination: buttons that move through pages.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::style::Length;
use kivact::ui::{FieldOrientation, PaginationMode, PaginationWindow, pagination};

pub(crate) fn page() -> Page {
    Page::new("pagination", "Pagination", "Components", include_str!("pagination.rs"))
        .description("Buttons that move through pages. pagination takes the number of pages and a signal of the zero-based page.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::pagination;")
        .align(PreviewAlign::Fill)
        .example(Example::new("basic", "Basic", "The page numbers between the previous and next buttons. has_more is for a total that is not known yet.", basic_pages))
        .example(Example::new("simple", "Simple", "arrows(false) leaves the numbers alone; siblings is how many show on either side of the page.", simple))
        .example(Example::new("select", "With Select", "PaginationMode::Arrows shows no numbers, beside a select for the rows on a page.", with_select))
        .example(Example::new("many", "Many pages", "PaginationWindow::Buffered keeps the row the same length, and first_last adds buttons to both ends.", many))
        .example(Example::new("field", "Page field", "PaginationMode::Input is a field to type the page number in.", page_field))
}

// example: basic
fn basic_pages() -> impl IntoView {
    let page = signal(1);
    pagination(3, page).has_more(true)
}
// end example

// example: simple
fn simple() -> impl IntoView {
    let page = signal(1);
    pagination(5, page).siblings(4).arrows(false)
}
// end example

// example: select
fn with_select() -> impl IntoView {
    let page = signal(1);
    let rows = signal(Some(25));
    let sizes = [10, 25, 50, 100].map(|size| ListItem::new(size, size.to_string()));
    row((
        field(
            "Rows per page",
            select(Vec::from(sizes), rows).style(style().width(80)),
        )
        .orientation(FieldOrientation::Horizontal)
        .style(style().width(Length::Auto)),
        pagination(8, page)
            .mode(PaginationMode::Arrows)
            .style(style().width(Length::Auto)),
    ))
    .style(
        style()
            .width(pct(100))
            .gap(16)
            .align_items(Align::Center)
            .justify_content(Justify::SpaceBetween),
    )
}
// end example

// example: many
fn many() -> impl IntoView {
    let page = signal(9);
    pagination(40, page)
        .first_last(true)
        .window(PaginationWindow::Buffered)
}
// end example

// example: field
fn page_field() -> impl IntoView {
    let page = signal(0);
    pagination(40, page)
        .mode(PaginationMode::Input)
        .summary(|at| text(move || at.with(|at| format!("of {}", at.count))))
}
// end example
