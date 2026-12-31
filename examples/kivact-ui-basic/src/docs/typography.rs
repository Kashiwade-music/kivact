//! Catalog page of Typography: headings, prose, lists, inline code and small text.

use catalog_shell::{Example, Page};
use kivact::prelude::*;
use kivact::ui::{heading, table, table_body, table_cell, table_head, table_header, table_row};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("typography", "Typography", "Components", include_str!("typography.rs"))
        .description("Text formatting: headings, paragraphs, quotes, lists and inline code. Unlike the 12 px Lyra components, the body is set at 16 px. The caller sets the spacing between blocks with gap.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::heading;\nuse kivact_ui_basic as basic;")
        .example(Example::new(
            "demo",
            "Demo",
            "The styles together, in one text.",
            demo,
        ))
        .example(Example::new(
            "headings",
            "Headings",
            "Headings h1 to h4. Each has Role::Heading and its level in the hierarchy.",
            headings,
        ))
        .example(Example::new(
            "prose",
            "Prose",
            "A paragraph and a quote. A quote has a 2 px line on the left and is shown in italics.",
            prose,
        ))
        .example(Example::new(
            "table",
            "Table",
            "A table in a text is the standard table.",
            prices,
        ))
        .example(Example::new(
            "list",
            "List",
            "bullet_list makes a bulleted list of strings.",
            list,
        ))
        .example(Example::new(
            "inline-code",
            "Inline code",
            "inline_code is in a monospace font and is drawn on a faint background.",
            inline_code,
        ))
        .example(Example::new(
            "text-styles",
            "Lead, large, small and muted",
            "A lead paragraph, large text, small text and muted text.",
            text_styles,
        ))
}

// example: demo
fn demo() -> impl IntoView {
    column((
        heading("Taxing Laughter", 1).style(style().text_align(TextAlign::Center)),
        basic::lead("Once upon a time, a lazy king told his advisors that the kingdom was out of money."),
        heading("The King's Plan", 2),
        basic::paragraph("The king thought long and hard, and finally came up with a brilliant plan: he would tax the jokes in the kingdom."),
        basic::blockquote(
            "After all, everyone enjoys a good joke, so it's only fair to pay for it.",
        ),
        heading("The Joke Tax", 3),
        basic::bullet_list(vec![
            "1st level of puns: 5 gold coins".to_string(),
            "2nd level of jokes: 10 gold coins".to_string(),
            "3rd level of one-liners: 20 gold coins".to_string(),
        ]),
        basic::paragraph("As a result, people stopped telling jokes, and the kingdom fell into a gloom."),
    ))
    .style(style().gap(24).width(pct(100)))
}
// end example

// example: headings
fn headings() -> impl IntoView {
    column((
        heading("Taxing Laughter", 1),
        heading("The People of the Kingdom", 2),
        heading("The Joke Tax", 3),
        heading("People stopped telling jokes", 4),
    ))
    .style(style().gap(16).width(pct(100)))
}
// end example

// example: prose
fn prose() -> impl IntoView {
    column((
        basic::paragraph("The king saw how happy his subjects were and repealed the joke tax."),
        basic::blockquote(
            "After all, everyone enjoys a good joke, so it's only fair to pay for it.",
        ),
    ))
    .style(style().gap(24).width(pct(100)))
}
// end example

// example: table
fn prices() -> impl IntoView {
    let line = |treasury: &'static str, mood: &'static str| {
        table_row((table_cell(treasury), table_cell(mood)))
    };
    table((
        table_header(table_row((
            table_head("King's Treasury"),
            table_head("People's happiness"),
        ))),
        table_body((
            line("Empty", "Overflowing"),
            line("Modest", "Satisfied"),
            line("Full", "Ecstatic"),
        )),
    ))
}
// end example

// example: list
fn list() -> impl IntoView {
    column((
        basic::paragraph(
            "The king thought long and hard, and finally came up with a brilliant plan:",
        ),
        basic::bullet_list(vec![
            "1st level of Jokes: 5 gold coins".to_string(),
            "2nd level of Jokes: 10 gold coins".to_string(),
            "3rd level of Jokes: 20 gold coins".to_string(),
        ]),
    ))
    .style(style().gap(16).width(pct(100)))
}
// end example

// example: inline-code
fn inline_code() -> impl IntoView {
    row((
        basic::paragraph("Install the crate with"),
        basic::inline_code("cargo add kivact"),
        basic::paragraph("and run it."),
    ))
    .style(style().gap(6).align_items(Align::Center))
}
// end example

// example: text-styles
fn text_styles() -> impl IntoView {
    column((
        basic::lead("A modal dialog that interrupts the user with important content."),
        basic::large("Are you absolutely sure?"),
        basic::small("Email address"),
        basic::muted("Enter your email address."),
    ))
    .style(style().gap(16).width(pct(100)))
}
// end example
