//! Catalog page of Button Group: buttons joined with inputs, text, menus and selects.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::style::{GridPlacement, Track};
use kivact::ui::{button_group, button_group_separator, button_group_text, input_group};
use kivact::view::{Orientation, OverlayAlign, Placement};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    layouts(Page::new("button-group", "Button Group", "Components", include_str!("button_group.rs"))
        .description("Joins related controls into one: buttons, inputs, selects and text cells share the line between them. Groups in a group stand 8 px apart.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::button_group;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "basic",
            "Basic",
            "Pass a label (the accessible name of the group) and a tuple of buttons.",
            basic,
        ))
        .example(Example::new(
            "input",
            "With Input",
            "An input is a member like a button.",
            with_input,
        ))
        .example(Example::new(
            "text",
            "With Text",
            "button_group_text is a cell of text that is not an action, such as a prefix or a unit.",
            with_text,
        ))
        .example(Example::new(
            "dropdown",
            "With Dropdown",
            "Attach a menu to a button of the group. The menu itself is not part of the group.",
            with_dropdown,
        ))
        .example(Example::new(
            "select",
            "With Select",
            "A select, an input and a button that fill the row. The input takes the room the others leave.",
            with_select,
        ))
        .example(Example::new(
            "icons",
            "With Icons",
            "hide_label leaves the icons; the labels stay as names.",
            with_icons,
        ))
        .example(Example::new(
            "input-group",
            "With Input Group",
            "An input group alone, to compare with.",
            with_input_group,
        ))
        .example(Example::new(
            "fields",
            "With Fields",
            "An input group can be a member too.",
            with_fields,
        ))
        .example(Example::new(
            "like",
            "With Like",
            "A button with its count.",
            with_like,
        )))
}

/// Groups of groups, sizes and directions.
fn layouts(page: Page) -> Page {
    page.example(Example::new(
        "select-input",
        "With Select and Input",
        "A unit before its number.",
        with_select_and_input,
    ))
    .example(Example::new(
        "nested",
        "Nested",
        "Groups in a group stand apart, and each joins its own members.",
        nested,
    ))
    .example(Example::new(
        "pagination",
        "Pagination",
        "size on the group is the size of its members.",
        pagination,
    ))
    .example(Example::new(
        "pagination-split",
        "Pagination Split",
        "Pages in one group and arrows in another.",
        pagination_split,
    ))
    .example(Example::new(
        "navigation",
        "Navigation",
        "A group of one button beside a group of two.",
        navigation,
    ))
    .example(Example::new(
        "alignment",
        "Text Alignment",
        "A label above the group. The group takes the same words as its accessible name.",
        text_alignment,
    ))
    .example(Example::new(
        "vertical",
        "Vertical",
        "Orientation::Vertical stacks the members.",
        vertical,
    ))
    .example(Example::new(
        "vertical-nested",
        "Vertical Nested",
        "Groups in a vertical group stack too.",
        vertical_nested,
    ))
    .example(Example::new(
        "separator",
        "Separator",
        "button_group_separator draws a line between buttons that have no border.",
        separator,
    ))
}

// example: basic
fn basic() -> impl IntoView {
    button_group(
        "Actions",
        (
            button("Button").variant(ButtonVariant::Outline),
            button("Another Button").variant(ButtonVariant::Outline),
        ),
    )
}
// end example

// example: input
fn with_input() -> impl IntoView {
    let input = || {
        text_input(signal(String::new()))
            .label("Text")
            .placeholder("Type something here...")
            .style(style().width(187))
    };
    let action = || button("Button").variant(ButtonVariant::Outline);
    column((
        button_group("Button first", (action(), input())),
        button_group("Input first", (input(), action())),
    ))
    .style(style().gap(16))
}
// end example

// example: text
fn with_text() -> impl IntoView {
    column((
        button_group(
            "Actions",
            (
                button_group_text("Text"),
                button("Another Button").variant(ButtonVariant::Outline),
            ),
        ),
        button_group(
            "GPU Size",
            (
                button_group_text("GPU Size"),
                text_input(signal(String::new()))
                    .label("GPU Size")
                    .placeholder("Type something here..."),
            ),
        ),
    ))
    .style(style().gap(16))
}
// end example

// example: dropdown
fn with_dropdown() -> impl IntoView {
    let more = || {
        button("More options")
            .icon(icon("chevron-down"))
            .hide_label(true)
            .variant(ButtonVariant::Outline)
    };
    let update = vec![
        MenuEntry::item("disable", "Disable"),
        MenuEntry::item("uninstall", "Uninstall").destructive(true),
    ];
    let follow = vec![
        MenuEntry::item("mute", "Mute Conversation").with_icon("volume-x"),
        MenuEntry::item("read", "Mark as Read").with_icon("check"),
        MenuEntry::item("report", "Report Conversation").with_icon("triangle-alert"),
        MenuEntry::item("block", "Block User").with_icon("user-round-x"),
        MenuEntry::item("share", "Share Conversation").with_icon("share"),
        MenuEntry::item("copy", "Copy Conversation").with_icon("copy"),
        MenuEntry::separator(),
        MenuEntry::item("delete", "Delete Conversation")
            .with_icon("trash")
            .destructive(true),
    ];
    column((
        button_group(
            "Update",
            (
                button("Update").variant(ButtonVariant::Outline),
                menu("More options", update)
                    .placement(Placement::Below.align(OverlayAlign::End))
                    .attach(more()),
            ),
        ),
        button_group(
            "Follow",
            (
                button("Follow").variant(ButtonVariant::Outline),
                menu("More options", follow)
                    .placement(Placement::Below.align(OverlayAlign::End))
                    .attach(more()),
            ),
        ),
    ))
    .style(style().gap(16))
}
// end example

// example: select
fn with_select() -> impl IntoView {
    let currencies = vec![
        ListItem::new("usd", "$"),
        ListItem::new("eur", "€"),
        ListItem::new("gbp", "£"),
    ];
    column((
        basic::label("Amount"),
        button_group(
            "Amount",
            (
                select(currencies, signal(Some("usd"))).label("Currency"),
                text_input(signal(String::new()))
                    .label("Amount")
                    .placeholder("Enter amount to send"),
                button("Send")
                    .icon(icon("arrow-right"))
                    .hide_label(true)
                    .variant(ButtonVariant::Outline),
            ),
        )
        .style(style().width(pct(100))),
    ))
    .style(style().width(pct(100)).gap(8))
}
// end example

// example: icons
fn with_icons() -> impl IntoView {
    let tool = |label: &'static str, name: &'static str| {
        button(label)
            .icon(icon(name))
            .hide_label(true)
            .variant(ButtonVariant::Outline)
    };
    button_group(
        "Transform",
        (
            tool("Flip horizontally", "flip-horizontal"),
            tool("Flip vertically", "flip-vertical"),
            tool("Rotate", "rotate-cw"),
        ),
    )
}
// end example

// example: input-group
fn with_input_group() -> impl IntoView {
    input_group(text_input(signal(String::new())).placeholder("Type to search..."))
        .label("Search")
        .start(icon("search"))
}
// end example

// example: fields
fn with_fields() -> impl IntoView {
    let step = |label: &'static str, name: &'static str| {
        button(label)
            .icon(icon(name))
            .hide_label(true)
            .variant(ButtonVariant::Outline)
    };
    let width = column((
        basic::label("Width"),
        button_group(
            "Width",
            (
                input_group(text_input(signal(String::new())))
                    .label("Width")
                    .start("W")
                    .end("px"),
                step("Decrease", "minus"),
                step("Increase", "plus"),
            ),
        )
        .style(style().width(pct(100))),
    ))
    .style(style().grid_column(GridPlacement::span(2)).gap(8));
    grid(width).style(
        style()
            .width(pct(100))
            .grid_template_columns((Track::fr(1), Track::fr(1), Track::fr(1)))
            .gap(16),
    )
}
// end example

// example: like
fn with_like() -> impl IntoView {
    button_group(
        "Like",
        (
            button("Like")
                .icon(icon("heart"))
                .variant(ButtonVariant::Outline),
            button("1.2K")
                .variant(ButtonVariant::Outline)
                .style(style().width(48).padding_x(0)),
        ),
    )
}
// end example

// example: select-input
fn with_select_and_input() -> impl IntoView {
    let units = vec![
        ListItem::new("hours", "Hours"),
        ListItem::new("days", "Days"),
        ListItem::new("weeks", "Weeks"),
    ];
    button_group(
        "Duration",
        (
            select(units, signal(Some("hours"))).label("Unit"),
            text_input(signal(String::new())).label("Duration"),
        ),
    )
}
// end example

// example: nested
fn nested() -> impl IntoView {
    button_group(
        "Message",
        (
            button_group(
                "Attach",
                button("Add")
                    .icon(icon("plus"))
                    .hide_label(true)
                    .variant(ButtonVariant::Outline),
            ),
            button_group(
                "Text",
                input_group(text_input(signal(String::new())).placeholder("Send a message..."))
                    .label("Message")
                    .end(tooltip("Voice Mode", icon("audio-lines")))
                    .style(style().width(208)),
            ),
        ),
    )
}
// end example

// example: pagination
fn pagination() -> impl IntoView {
    let page = |label: &'static str| button(label).variant(ButtonVariant::Outline);
    button_group(
        "Pages",
        (
            page("Previous").icon(icon("arrow-left")),
            page("1"),
            page("2"),
            page("3"),
            page("4"),
            page("5"),
            page("Next").end(icon("arrow-right")),
        ),
    )
    .size(ControlSize::Small)
}
// end example

// example: pagination-split
fn pagination_split() -> impl IntoView {
    let page = |label: &'static str| button(label).variant(ButtonVariant::Outline);
    let arrow = |label: &'static str, name: &'static str| {
        button(label)
            .icon(icon(name))
            .hide_label(true)
            .variant(ButtonVariant::Outline)
            .size(ControlSize::ExtraSmall)
    };
    button_group(
        "Pagination",
        (
            button_group(
                "Pages",
                (page("1"), page("2"), page("3"), page("4"), page("5")),
            )
            .size(ControlSize::Small),
            button_group(
                "Neighbours",
                (
                    arrow("Previous", "arrow-left"),
                    arrow("Next", "arrow-right"),
                ),
            ),
        ),
    )
}
// end example

// example: navigation
fn navigation() -> impl IntoView {
    let arrow = |label: &'static str, name: &'static str| {
        button(label)
            .icon(icon(name))
            .hide_label(true)
            .variant(ButtonVariant::Outline)
    };
    button_group(
        "Navigation",
        (
            button_group(
                "History",
                (arrow("Back", "arrow-left"), arrow("Forward", "arrow-right")),
            ),
            button_group("Single navigation button", arrow("Up", "arrow-left")),
        ),
    )
}
// end example

// example: alignment
fn text_alignment() -> impl IntoView {
    let side = |label: &'static str| button(label).variant(ButtonVariant::Outline);
    column((
        basic::label("Text Alignment"),
        button_group(
            "Text Alignment",
            (side("Left"), side("Center"), side("Right"), side("Justify")),
        )
        .size(ControlSize::Small),
    ))
    .style(style().gap(8))
}
// end example

// example: vertical
fn vertical() -> impl IntoView {
    let step = |label: &'static str, name: &'static str| {
        button(label)
            .icon(icon(name))
            .hide_label(true)
            .variant(ButtonVariant::Outline)
    };
    button_group(
        "Media controls",
        (step("Increase", "plus"), step("Decrease", "minus")),
    )
    .orientation(Orientation::Vertical)
}
// end example

// example: vertical-nested
fn vertical_nested() -> impl IntoView {
    let tool = |label: &'static str, name: &'static str| {
        button(label)
            .icon(icon(name))
            .hide_label(true)
            .variant(ButtonVariant::Outline)
    };
    button_group(
        "Design tools palette",
        (
            button_group(
                "Page",
                (
                    tool("Search", "search"),
                    tool("Copy", "copy"),
                    tool("Share", "share"),
                ),
            )
            .orientation(Orientation::Vertical),
            button_group(
                "Transform",
                (
                    tool("Flip horizontally", "flip-horizontal"),
                    tool("Flip vertically", "flip-vertical"),
                    tool("Rotate", "rotate-cw"),
                ),
            )
            .orientation(Orientation::Vertical),
            button_group("Remove", tool("Delete", "trash")),
        ),
    )
    .orientation(Orientation::Vertical)
}
// end example

// example: separator
fn separator() -> impl IntoView {
    button_group(
        "Clipboard",
        (
            button("Copy").variant(ButtonVariant::Secondary),
            button_group_separator(),
            button("Paste").variant(ButtonVariant::Secondary),
        ),
    )
}
// end example
