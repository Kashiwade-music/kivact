//! Catalog page of Switch: label, card, disabled, sizes and invalid.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::{FieldOrientation, FieldVariant};

pub(crate) fn page() -> Page {
    Page::new("switch", "Switch", "Components", include_str!("switch.rs"))
        .description("A switch that turns a setting on and off. It is the standard kivact::ui::switch in the Lyra look.")
        .usage("use kivact::prelude::*;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "basic",
            "Basic",
            "Pass a label and a bool signal. A click or Space turns it over.",
            basic,
        ))
        .example(Example::new(
            "description",
            "With Description",
            "FieldVariant::Card makes the whole field pressable; selected tints it while the switch is on.",
            description,
        ))
        .example(Example::new(
            "label",
            "With Label",
            "The switch draws its label, and a press on the label turns it over too.",
            with_label,
        ))
        .example(Example::new(
            "disabled",
            "Disabled",
            "A disabled switch is drawn faint and cannot be operated.",
            disabled,
        ))
        .example(Example::new(
            "sizes",
            "Sizes",
            "ControlSize::Small is a smaller switch beside the same label.",
            sizes,
        ))
        .example(Example::new(
            "invalid",
            "Invalid",
            "invalid draws the border and the ring in the destructive color.",
            invalid,
        ))
}

// example: basic
fn basic() -> impl IntoView {
    switch("Airplane Mode", signal(false))
}
// end example

// example: description
fn description() -> impl IntoView {
    let shared = signal(false);
    field(
        "Share across devices",
        switch("Share across devices", shared),
    )
    .hint("Focus is shared across devices, and turns off when you leave the app.")
    .orientation(FieldOrientation::Horizontal)
    .variant(FieldVariant::Card)
    .selected(shared)
}
// end example

// example: label
fn with_label() -> impl IntoView {
    switch("Bluetooth", signal(true))
}
// end example

// example: disabled
fn disabled() -> impl IntoView {
    column((
        switch("Disabled (Unchecked)", signal(false)).disabled(true),
        switch("Disabled (Checked)", signal(true)).disabled(true),
    ))
    .style(style().gap(48))
}
// end example

// example: sizes
fn sizes() -> impl IntoView {
    column((
        switch("Small", signal(false)).size(ControlSize::Small),
        switch("Default", signal(false)),
    ))
    .style(style().gap(48))
}
// end example

// example: invalid
fn invalid() -> impl IntoView {
    let agreed = signal(false);
    switch("Share usage data", agreed).invalid(move || !agreed.get())
}
// end example
