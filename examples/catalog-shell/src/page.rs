//! Role: Render one documentation page: header, usage and example panels with code.

use crate::model::{BLEED_HEIGHT, Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::view::Node;
use kivact::view::Scroll;

/// The scrolling page of `page`; a new page starts at the top.
pub(crate) fn page_view(page: &Page) -> Scroll {
    scroll(column(content(page)).style(style().align_items(Align::Center)))
        .test_id("catalog-page")
        .style(style().flex_grow(1).min_height(0))
}

/// The width of a [`PreviewAlign::Fill`] demo that is not wide, padding included.
const DEMO_WIDTH: f64 = 448.0;

fn content(page: &Page) -> Node {
    let header = column((
        breadcrumb(page.name),
        kivact::ui::heading(page.name, 1).test_id("catalog-title"),
        lead(page.description),
    ))
    .style(style().gap(12));
    let usage = (!page.usage.is_empty()).then(|| {
        column((
            kivact::ui::heading("Usage", 2),
            code_block(page.usage.to_string(), "catalog-usage-code".to_string()),
        ))
        .style(style().gap(16))
    });
    let examples = page
        .examples
        .iter()
        .map(|example| example_section(page, example))
        .collect::<Vec<_>>();
    column((header, usage, examples)).style(
        style()
            .width(pct(100))
            .max_width(if page.align == PreviewAlign::Fill {
                1024
            } else {
                768
            })
            .padding_x(48)
            .padding_y(40)
            .gap(40),
    )
}

fn breadcrumb(name: &'static str) -> impl IntoView {
    kivact::ui::breadcrumb(vec![
        kivact::interaction::ListItem::new("root", "Components"),
        kivact::interaction::ListItem::new("current", name),
    ])
    .separator(|| icon("chevron-right").style(style().size(14, 14)))
    .style(style().font_size(14))
}

/// The page's explanation: 16 px in the muted text color.
fn lead(content: &'static str) -> Node {
    text(content).style(style().font_size(16).color(color::TEXT_MUTED))
}

/// An example's title: 20 px semibold on a 28 px line (shadcn docs' `h3`).
fn example_title(title: &'static str) -> Node {
    text(title).role(Role::Heading).level(3).style(
        style()
            .font_size(20)
            .line_height(1.4)
            .font_weight(600)
            .color(color::TEXT),
    )
}

/// Explanatory prose: 14 px on a 24 px line.
fn prose(content: &'static str) -> Node {
    text(content).style(
        style()
            .font_size(14)
            .line_height(24.0 / 14.0)
            .color(color::TEXT),
    )
}

/// The demo of `example` in the box of shadcn's example pages: 48 px of
/// padding around a column that starts its parts at the left, or centers them
/// ([`centered`](Example::centered)), 24 px apart. A [`bleed`](Example::bleed) demo fills a box of a fixed height instead.
pub fn demo(example: &Example) -> Node {
    if example.bleed {
        return column(example.view()).style(
            style()
                .width(pct(100))
                .height(BLEED_HEIGHT)
                .flex_shrink(0)
                .overflow(Overflow::Hidden),
        );
    }
    column(example.view()).style(
        style()
            .width(pct(100))
            .flex_shrink(0)
            .padding(48)
            .gap(24)
            .align_items(if example.centered {
                Align::Center
            } else {
                Align::Start
            }),
    )
}

/// An example's heading, its explanation, the live preview and the code that built it.
fn example_section(page: &Page, example: &Example) -> Node {
    let prefix = format!("example-{}-{}", page.slug, example.id);
    let boxed = style()
        .min_height(200)
        .align_items(Align::Center)
        .border(1, color::BORDER);
    let aligned =
        |along| column(example.view()).style(boxed.clone().padding(40).justify_content(along));
    let preview = match page.align {
        _ if example.bleed => column(demo(example)).style(boxed),
        PreviewAlign::Center => aligned(Justify::Center),
        PreviewAlign::Start => aligned(Justify::Start),
        PreviewAlign::End => aligned(Justify::End),
        PreviewAlign::Fill if example.wide => column(demo(example)).style(boxed),
        PreviewAlign::Fill => {
            column(demo(example).style(style().max_width(DEMO_WIDTH))).style(boxed)
        }
    }
    .test_id(format!("{prefix}-preview"));
    let code = code_block(page.snippet(example.id), format!("{prefix}-code"))
        .style(style().margin_top(-1));
    column((
        example_title(example.title),
        prose(example.description),
        column((preview, code)),
    ))
    .style(style().gap(12))
}

/// A "Rust" block whose copy button writes `snippet` to the clipboard.
fn code_block(snippet: String, test_id: String) -> kivact::ui::CodeBlock {
    kivact::ui::code_block(snippet)
        .highlight(kivact::ui::syntax_highlighter(kivact::ui::rust_tokens))
        .title("Rust")
        .test_id(test_id)
}
