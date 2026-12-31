//! Catalog page of Separator: rules between blocks, words, menu columns and rows.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::view::Orientation;
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new(
        "separator",
        "Separator",
        "Components",
        include_str!("separator.rs"),
    )
    .description("A line of 1 px between two parts of the content.")
    .usage("use kivact::prelude::*;\nuse kivact::view::Orientation;\nuse kivact_ui_basic as basic;")
    .align(PreviewAlign::Fill)
    .example(Example::new(
        "horizontal",
        "Horizontal",
        "The line is as wide as its parent.",
        horizontal,
    ))
    .example(Example::new(
        "vertical",
        "Vertical",
        "With Orientation::Vertical it is as tall as the row it is in.",
        vertical,
    ))
    .example(Example::new(
        "menu",
        "Vertical Menu",
        "Lines between columns of text.",
        menu,
    ))
    .example(Example::new(
        "list",
        "In List",
        "Lines between the rows of a list.",
        list,
    ))
}

/// The 14 px text of this page.
fn body() -> Style {
    style().font_size(14).line_height(20.0 / 14.0)
}

// example: horizontal
fn horizontal() -> impl IntoView {
    column((
        column((
            text("shadcn/ui").style(style().line_height(1).font_weight(500)),
            text("The Foundation for your Design System")
                .style(style().color(basic::MUTED_FOREGROUND)),
        ))
        .style(style().gap(4)),
        basic::separator(),
        text("A set of beautifully designed components that you can customize, extend, and build on."),
    ))
    .style(body().width(pct(100)).gap(16))
}
// end example

// example: vertical
fn vertical() -> impl IntoView {
    row((
        text("Blog"),
        basic::separator().orientation(Orientation::Vertical),
        text("Docs"),
        basic::separator().orientation(Orientation::Vertical),
        text("Source"),
    ))
    .style(body().height(20).align_items(Align::Center).gap(16))
}
// end example

// example: menu
fn menu() -> impl IntoView {
    let entry = |title: &'static str, note: &'static str| {
        column((
            text(title).style(style().font_weight(500)),
            text(note).style(
                style()
                    .font_size(12)
                    .line_height(16.0 / 12.0)
                    .color(basic::MUTED_FOREGROUND),
            ),
        ))
        .style(style().gap(4))
    };
    row((
        entry("Settings", "Manage preferences"),
        basic::separator().orientation(Orientation::Vertical),
        entry("Account", "Profile & security"),
        basic::separator().orientation(Orientation::Vertical),
        entry("Help", "Support & docs"),
    ))
    .style(body().width(pct(100)).align_items(Align::Center).gap(16))
}
// end example

// example: list
fn list() -> impl IntoView {
    let entry = |name: &'static str, value: &'static str| {
        row((
            text(name),
            text(value).style(style().color(basic::MUTED_FOREGROUND)),
        ))
        .style(
            style()
                .align_items(Align::Center)
                .justify_content(Justify::SpaceBetween),
        )
    };
    column((
        entry("Item 1", "Value 1"),
        basic::separator(),
        entry("Item 2", "Value 2"),
        basic::separator(),
        entry("Item 3", "Value 3"),
    ))
    .style(body().width(pct(100)).gap(8))
}
// end example
