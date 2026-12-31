//! Catalog page of Kbd: single keys, groups, icons, keys in other components and shortcuts.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::{input_group, kbd, kbd_key};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("kbd", "Kbd", "Components", include_str!("kbd.rs"))
        .description("Shows a key of the keyboard, or a shortcut.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::{kbd, kbd_key};\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "basic",
            "Basic",
            "kbd_key is one key cap with the text you write.",
            single_keys,
        ))
        .example(Example::new(
            "modifiers",
            "Modifier Keys",
            "Two keys side by side.",
            modifier_keys,
        ))
        .example(Example::new(
            "group",
            "KbdGroup",
            "kbd_group sets the keys of one shortcut close together.",
            group,
        ))
        .example(Example::new("arrows", "Arrow Keys", "The signs of the arrow keys.", arrow_keys))
        .example(Example::new(
            "icons",
            "With Icons",
            "hide_label shows only the icon. The label is still read.",
            with_icons,
        ))
        .example(Example::new(
            "icons-text",
            "With Icons and Text",
            "icon goes before the text.",
            with_icons_and_text,
        ))
        .example(Example::new(
            "input-group",
            "InputGroup",
            "A key at the start of a field.",
            in_input_group,
        ))
        .example(Example::new(
            "tooltip",
            "Tooltip",
            "On a tooltip the key takes the inverted colors by itself.",
            in_tooltip,
        ))
        .example(Example::new(
            "samp",
            "With samp",
            "Sample output in the monospace font.",
            with_samp,
        ))
        .example(Example::new(
            "shortcut",
            "Shortcut",
            "kbd takes a whole shortcut. mod is Ctrl, and Command on a Mac.",
            shortcut,
        ))
}

// example: basic
fn single_keys() -> impl IntoView {
    row((kbd_key("Ctrl"), kbd_key("⌘K"), kbd_key("Ctrl + B")))
        .style(style().align_items(Align::Center).gap(8))
}
// end example

// example: modifiers
fn modifier_keys() -> impl IntoView {
    row((kbd_key("⌘"), kbd_key("C"))).style(style().align_items(Align::Center).gap(8))
}
// end example

// example: group
fn group() -> impl IntoView {
    basic::kbd_group((kbd_key("Ctrl"), kbd_key("Shift"), kbd_key("P")))
}
// end example

// example: arrows
fn arrow_keys() -> impl IntoView {
    row((kbd_key("↑"), kbd_key("↓"), kbd_key("←"), kbd_key("→")))
        .style(style().align_items(Align::Center).gap(8))
}
// end example

// example: icons
fn with_icons() -> impl IntoView {
    let key = |label, name| kbd_key(label).icon(icon(name)).hide_label(true);
    basic::kbd_group((
        key("Voice", "circle-dashed"),
        key("Left", "arrow-left"),
        key("Right", "arrow-right"),
    ))
}
// end example

// example: icons-text
fn with_icons_and_text() -> impl IntoView {
    basic::kbd_group((
        kbd_key("Left").icon(icon("arrow-left")),
        kbd_key("Voice Enabled").icon(icon("circle-dashed")),
    ))
}
// end example

// example: input-group
fn in_input_group() -> impl IntoView {
    let value = signal(String::new());
    input_group(text_input(value))
        .label("Command")
        .start(kbd_key("Space"))
}
// end example

// example: tooltip
fn in_tooltip() -> impl IntoView {
    let save = button("Save Changes")
        .variant(ButtonVariant::Outline)
        .size(ControlSize::Small)
        .icon(icon("save"))
        .hide_label(true);
    row(tooltip("Save Changes", save).content(|| {
        row((text("Save Changes"), kbd_key("S"))).style(style().align_items(Align::Center).gap(8))
    }))
}
// end example

// example: samp
fn with_samp() -> impl IntoView {
    row(kbd_key("File").style(style().font_family("monospace")))
}
// end example

// example: shortcut
fn shortcut() -> impl IntoView {
    row((kbd("mod+K"), kbd("mod+shift+P"), kbd("escape")))
        .style(style().align_items(Align::Center).gap(16))
}
// end example
