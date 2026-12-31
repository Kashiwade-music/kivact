//! Catalog page of Link: a link alone, links in a paragraph, underlines and links that leave the app.

use catalog_shell::{Example, Page};
use kivact::prelude::*;
use kivact::ui::{LinkUnderline, link, link_span, link_text};
use kivact::view::span;
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("link", "Link", "Components", include_str!("link.rs"))
        .description("Text that opens another page of the app, or a page in the browser.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::{link, link_span, link_text};")
        .example(Example::new(
            "basic",
            "Basic",
            "link takes its text. on_press says what it opens. It has the font and the color around it.",
            basic_link,
        ))
        .example(Example::new(
            "text",
            "In a Paragraph",
            "link_text joins strings, spans and link_spans into one text. The links wrap with it, and Tab reaches each of them.",
            in_a_paragraph,
        ))
        .example(Example::new(
            "underline",
            "Underline",
            "underline chooses when a link is underlined: always, on hover or never.",
            underlines,
        ))
        .example(Example::new(
            "external",
            "External",
            "external marks a link that leaves the app, also for assistive technology.",
            external,
        ))
}

// example: basic
fn basic_link() -> impl IntoView {
    let visits = signal(0);
    column((
        link("Read the guide").on_press(move || visits.update(|count| *count += 1)),
        basic::muted(move || format!("Opened {} times", visits.get())),
    ))
    .style(style().align_items(Align::Center).gap(8))
}
// end example

// example: text
fn in_a_paragraph() -> impl IntoView {
    let opened = signal("nothing yet");
    column((
        link_text((
            "By clicking continue, you agree to our ",
            link_span("Terms of Service", move || opened.set("the terms")),
            " and ",
            link_span("Privacy Policy", move || opened.set("the policy")),
            ". Both are ",
            span("short").font_weight(600),
            ".",
        ))
        .style(
            style()
                .width(280)
                .line_height(1.625)
                .text_align(TextAlign::Center)
                .color(basic::MUTED_FOREGROUND),
        ),
        basic::muted(move || format!("Opened: {}", opened.get())),
    ))
    .style(style().align_items(Align::Center).gap(12))
}
// end example

// example: underline
fn underlines() -> impl IntoView {
    row((
        link("Always")
            .underline(LinkUnderline::Always)
            .on_press(|| {}),
        link("On hover")
            .underline(LinkUnderline::Hover)
            .on_press(|| {}),
        link("Never")
            .underline(LinkUnderline::Never)
            .on_press(|| {}),
    ))
    .style(style().gap(16))
}
// end example

// example: external
fn external() -> impl IntoView {
    link("Status page").external(true).on_press(|| {})
}
// end example
