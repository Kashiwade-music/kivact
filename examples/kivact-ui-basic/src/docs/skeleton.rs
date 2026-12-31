//! Catalog page of Skeleton: placeholders of an avatar, a card, text, a form and a table.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::{SkeletonShape, card, skeleton};

pub(crate) fn page() -> Page {
    Page::new("skeleton", "Skeleton", "Components", include_str!("skeleton.rs"))
        .description("Shows where content will be while it loads. It does not pulse when the user prefers less motion.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::{SkeletonShape, skeleton};")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "avatar",
            "Avatar",
            "style sets the size. SkeletonShape::Circle is round.",
            avatar,
        ))
        .example(Example::new(
            "card",
            "Card",
            "Two lines in the header and a square below.",
            card_placeholder,
        ))
        .example(Example::new("text", "Text", "Three lines, the last one shorter.", text_lines))
        .example(Example::new("form", "Form", "Two fields and a button.", form))
        .example(Example::new(
            "table",
            "Table",
            "Rows whose first column takes the space that is left.",
            table,
        ))
}

// example: avatar
fn avatar() -> impl IntoView {
    row((
        skeleton()
            .shape(SkeletonShape::Circle)
            .style(style().size(40, 40).flex_shrink(0)),
        column((
            skeleton().style(style().size(150, 16)),
            skeleton().style(style().size(100, 16)),
        ))
        .style(style().gap(8)),
    ))
    .style(style().align_items(Align::Center).gap(16))
}
// end example

// example: card
fn card_placeholder() -> impl IntoView {
    card(skeleton().style(style().width(pct(100)).aspect_ratio(1))).header(
        column((
            skeleton().style(style().width(pct(100.0 * 2.0 / 3.0)).height(16)),
            skeleton().style(style().width(pct(50)).height(16)),
        ))
        .style(style().flex_grow(1).gap(4)),
    )
}
// end example

// example: text
fn text_lines() -> impl IntoView {
    column((
        skeleton().style(style().height(16)),
        skeleton().style(style().height(16)),
        skeleton().style(style().width(pct(75)).height(16)),
    ))
    .style(style().gap(8))
}
// end example

// example: form
fn form() -> impl IntoView {
    let field = |label_width: f64| {
        column((
            skeleton().style(style().size(label_width, 16)),
            skeleton().style(style().height(40)),
        ))
        .style(style().gap(12))
    };
    column((
        field(80.0),
        field(96.0),
        skeleton().style(style().size(96, 36)),
    ))
    .style(style().gap(28))
}
// end example

// example: table
fn table() -> impl IntoView {
    let line = || {
        row((
            skeleton().style(style().flex_grow(1).flex_basis(0).height(16)),
            skeleton().style(style().size(96, 16)),
            skeleton().style(style().size(80, 16)),
        ))
        .style(style().gap(16))
    };
    column((line(), line(), line())).style(style().gap(8))
}
// end example
