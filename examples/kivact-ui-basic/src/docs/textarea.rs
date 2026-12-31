//! Catalog page of Textarea: alone, invalid, in a field and disabled.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("textarea", "Textarea", "Components", include_str!("textarea.rs"))
        .description("A field for several lines of text. It is the standard kivact::ui::text_area in the Lyra look.")
        .usage("use kivact::prelude::*;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "basic",
            "Basic",
            "Pass a signal, a label and a placeholder. Enter starts a new line, and the height grows from 64 px with the text.",
            basic,
        ))
        .example(Example::new(
            "invalid",
            "Invalid",
            "invalid draws the border and the ring in the destructive color.",
            invalid,
        ))
        .example(Example::new(
            "label",
            "With Label",
            "In a field the label of the field names the text area.",
            with_label,
        ))
        .example(Example::new(
            "description",
            "With Description",
            "hint on the field adds a description.",
            with_description,
        ))
        .example(Example::new(
            "disabled",
            "Disabled",
            "A disabled text area is drawn faint and cannot be edited.",
            disabled,
        ))
        .example(Example::new(
            "with-button",
            "With Button",
            "The character count follows the signal.",
            with_button,
        ))
}

// example: basic
fn basic() -> impl IntoView {
    text_area(signal(String::new()))
        .label("Message")
        .placeholder("Type your message here.")
}
// end example

// example: invalid
fn invalid() -> impl IntoView {
    text_area(signal(String::new()))
        .label("Message")
        .placeholder("Type your message here.")
        .invalid(true)
}
// end example

// example: label
fn with_label() -> impl IntoView {
    field(
        "Message",
        text_area(signal(String::new())).placeholder("Type your message here."),
    )
}
// end example

// example: description
fn with_description() -> impl IntoView {
    field(
        "Message",
        text_area(signal(String::new())).placeholder("Type your message here."),
    )
    .hint("Type your message and press enter to send.")
}
// end example

// example: disabled
fn disabled() -> impl IntoView {
    field(
        "Message",
        text_area(signal(String::new()))
            .placeholder("Type your message here.")
            .disabled(true),
    )
}
// end example

// example: with-button
fn with_button() -> impl IntoView {
    let message = signal(String::new());
    column((
        text_area(message)
            .label("Your message")
            .placeholder("Type your message here."),
        basic::muted(move || format!("{} characters", message.with(|text| text.chars().count()))),
        button("Send message"),
    ))
    .style(style().gap(8))
}
// end example
