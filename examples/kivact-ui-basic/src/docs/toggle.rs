//! Catalog page of Toggle: icons, outline, sizes, beside buttons and disabled.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::toggle_button;
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("toggle", "Toggle", "Components", include_str!("toggle.rs"))
        .description("A button that stays pressed until it is pressed again.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::toggle_button;\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "basic",
            "Basic",
            "Pass a label and a bool signal, which holds the pressed state. hide_label shows only the icon.",
            basic,
        ))
        .example(Example::new(
            "outline",
            "Outline",
            "ToggleVariant::Outline draws a border.",
            outline,
        ))
        .example(Example::new(
            "sizes",
            "Sizes",
            "Small, Medium and Large are 28, 32 and 36 px high.",
            sizes,
        ))
        .example(Example::new(
            "button-text",
            "With Button Text",
            "A toggle is as high as a button of the same size.",
            with_button_text,
        ))
        .example(Example::new(
            "button-icon",
            "With Button Icon",
            "With hide_label both are squares of the same size.",
            with_button_icon,
        ))
        .example(Example::new(
            "button-icon-text",
            "With Button Icon + Text",
            "icon takes the same icon on a toggle as on a button.",
            with_button_icon_text,
        ))
        .example(Example::new(
            "disabled",
            "Disabled",
            "A disabled toggle is drawn faint and cannot be pressed.",
            disabled,
        ))
        .example(Example::new(
            "icon",
            "With Icon",
            "A toggle with an icon, with and without its label.",
            with_icon,
        ))
}

// example: basic
fn basic() -> impl IntoView {
    row((
        toggle_button("Toggle bold", signal(true))
            .icon(icon("bold"))
            .hide_label(true),
        toggle_button("Toggle italic", signal(false))
            .icon(icon("italic"))
            .hide_label(true),
        toggle_button("Toggle underline", signal(false))
            .icon(icon("underline"))
            .hide_label(true),
    ))
    .style(style().gap(8))
}
// end example

// example: outline
fn outline() -> impl IntoView {
    row((
        toggle_button("Italic", signal(false))
            .icon(icon("italic"))
            .variant(basic::ToggleVariant::Outline),
        toggle_button("Bold", signal(false))
            .icon(icon("bold"))
            .variant(basic::ToggleVariant::Outline),
    ))
    .style(style().gap(8))
}
// end example

// example: sizes
fn sizes() -> impl IntoView {
    let sized = |label, size| {
        toggle_button(label, signal(false))
            .size(size)
            .variant(basic::ToggleVariant::Outline)
    };
    row((
        sized("Small", ControlSize::Small),
        sized("Default", ControlSize::Medium),
        sized("Large", ControlSize::Large),
    ))
    .style(style().gap(8).align_items(Align::Center))
}
// end example

// example: button-text
fn with_button_text() -> impl IntoView {
    let pair = |size| {
        row((
            button("Button").variant(ButtonVariant::Outline).size(size),
            toggle_button("Toggle", signal(false))
                .variant(basic::ToggleVariant::Outline)
                .size(size),
        ))
        .style(style().gap(8))
    };
    column((
        pair(ControlSize::Small),
        pair(ControlSize::Medium),
        pair(ControlSize::Large),
    ))
    .style(style().gap(16))
}
// end example

// example: button-icon
fn with_button_icon() -> impl IntoView {
    let pair = |name: &'static str, size| {
        row((
            button("Button")
                .icon(icon(name))
                .hide_label(true)
                .variant(ButtonVariant::Outline)
                .size(size),
            toggle_button("Toggle", signal(false))
                .icon(icon(name))
                .hide_label(true)
                .variant(basic::ToggleVariant::Outline)
                .size(size),
        ))
        .style(style().gap(8))
    };
    column((
        pair("bold", ControlSize::Small),
        pair("italic", ControlSize::Medium),
        pair("underline", ControlSize::Large),
    ))
    .style(style().gap(16))
}
// end example

// example: button-icon-text
fn with_button_icon_text() -> impl IntoView {
    let pair = |name: &'static str, size| {
        row((
            button("Button")
                .icon(icon(name))
                .variant(ButtonVariant::Outline)
                .size(size),
            toggle_button("Toggle", signal(false))
                .icon(icon(name))
                .variant(basic::ToggleVariant::Outline)
                .size(size),
        ))
        .style(style().gap(8))
    };
    column((
        pair("bold", ControlSize::Small),
        pair("italic", ControlSize::Medium),
        pair("underline", ControlSize::Large),
    ))
    .style(style().gap(16))
}
// end example

// example: disabled
fn disabled() -> impl IntoView {
    row((
        toggle_button("Disabled", signal(false)).disabled(true),
        toggle_button("Disabled", signal(false))
            .variant(basic::ToggleVariant::Outline)
            .disabled(true),
    ))
    .style(style().gap(8))
}
// end example

// example: icon
fn with_icon() -> impl IntoView {
    row((
        toggle_button("Toggle bookmark", signal(true))
            .icon(icon("bookmark"))
            .hide_label(true),
        toggle_button("Bookmark", signal(false))
            .icon(icon("bookmark"))
            .variant(basic::ToggleVariant::Outline),
    ))
    .style(style().gap(8))
}
// end example
