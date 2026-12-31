//! Catalog page of Label: the label of a check box, an input and a text area.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("label", "Label", "Components", include_str!("label.rs"))
        .description("The text that names a control. field and checkbox draw their own label; use basic::label in a layout of your own.")
        .usage("use kivact::prelude::*;\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "checkbox",
            "With Checkbox",
            "A check box draws its own label.",
            with_checkbox,
        ))
        .example(Example::new(
            "input",
            "With Input",
            "target takes the node of the control: a press on the label moves focus to it.",
            with_input,
        ))
        .example(Example::new(
            "disabled",
            "Disabled",
            "A disabled label is drawn faint.",
            disabled,
        ))
        .example(Example::new(
            "textarea",
            "With Textarea",
            "The target can be any control.",
            with_textarea,
        ))
}

// example: checkbox
fn with_checkbox() -> impl IntoView {
    checkbox("Accept terms and conditions", signal(false))
}
// end example

// example: input
fn with_input() -> impl IntoView {
    let input = node_ref();
    column((
        basic::label("Username").target(input),
        text_input(signal(String::new()))
            .label("Username")
            .placeholder("Username")
            .node_ref(input),
    ))
    .style(style().width(pct(100)).gap(8))
}
// end example

// example: disabled
fn disabled() -> impl IntoView {
    let input = node_ref();
    column((
        basic::label("Disabled").target(input).disabled(true),
        text_input(signal(String::new()))
            .label("Disabled")
            .placeholder("Disabled")
            .disabled(true)
            .node_ref(input),
    ))
    .style(style().width(pct(100)).gap(8))
}
// end example

// example: textarea
fn with_textarea() -> impl IntoView {
    let input = node_ref();
    column((
        basic::label("Message").target(input),
        text_area(signal(String::new()))
            .label("Message")
            .placeholder("Message")
            .node_ref(input),
    ))
    .style(style().width(pct(100)).gap(8))
}
// end example
