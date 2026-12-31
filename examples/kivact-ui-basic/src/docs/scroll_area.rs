//! Catalog page of Scroll Area: a box that scrolls what does not fit.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::view::{ImageFit, ScrollAxes, rich_text, span};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new(
        "scroll-area",
        "Scroll Area",
        "Components",
        include_str!("scroll_area.rs"),
    )
    .description(
        "A box that scrolls what does not fit, with a slim bar. Give it a size with style.",
    )
    .usage("use kivact::prelude::*;\nuse kivact_ui_basic as basic;")
    .align(PreviewAlign::Fill)
    .example(
        Example::new(
            "vertical",
            "Vertical",
            "A list taller than its box.",
            vertical,
        )
        .centered(),
    )
    .example(
        Example::new(
            "horizontal",
            "Horizontal",
            "axes chooses the directions that scroll.",
            horizontal,
        )
        .centered(),
    )
    .example(Example::new(
        "both",
        "Both",
        "ScrollAxes::Both scrolls in both directions.",
        both,
    ))
}

// example: vertical
fn vertical() -> impl IntoView {
    let tags = (1..=50).rev().map(|n| {
        column((
            text(format!("v1.2.0-beta.{n}")).style(style().font_size(14).line_height(20.0 / 14.0)),
            basic::separator().style(style().margin_y(8)),
        ))
        .into_view()
    });
    basic::scroll_area(
        column((
            text("Tags").style(
                style()
                    .font_size(14)
                    .line_height(1)
                    .font_weight(500)
                    .margin_bottom(16),
            ),
            tags.collect::<Vec<_>>(),
        ))
        .style(style().padding(16)),
    )
    .style(
        style()
            .size(192, 288)
            .border(1, basic::BORDER)
            .border_radius(8),
    )
}
// end example

// example: horizontal
fn horizontal() -> impl IntoView {
    let photo: &'static [u8] = include_bytes!("../../assets/images/landscape.png");
    let works = ["Ornella Binni", "Tom Byrom", "Vladimir Malyavko"].map(|artist| {
        column((
            row(image(photo)
                .name(format!("Photo by {artist}"))
                .fit(ImageFit::Cover)
                .style(style().size(300, 400)))
            .style(style().border_radius(8).clip(true)),
            rich_text(vec![
                span("Photo by "),
                span(artist).font_weight(600).color(basic::FOREGROUND),
            ])
            .style(
                style()
                    .padding_top(8)
                    .font_size(12)
                    .line_height(16.0 / 12.0)
                    .color(basic::MUTED_FOREGROUND),
            ),
        ))
        .style(style().flex_shrink(0))
    });
    basic::scroll_area(row(Vec::from(works)).style(style().gap(16)))
        .axes(ScrollAxes::Horizontal)
        .style(
            style()
                .max_width(384)
                .padding(16)
                .border(1, basic::BORDER)
                .border_radius(8),
        )
}
// end example

// example: both
fn both() -> impl IntoView {
    let rows = (1..=20).map(|r| {
        let cells =
            (1..=8).map(|c| text(format!("R{r} C{c}")).style(style().width(64).flex_shrink(0)));
        row(cells.collect::<Vec<_>>()).style(style().height(24))
    });
    basic::scroll_area(column(rows.collect::<Vec<_>>()))
        .axes(ScrollAxes::Both)
        .style(style().size(240, 180).border(1, basic::BORDER))
}
// end example
