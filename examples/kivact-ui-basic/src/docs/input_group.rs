//! Catalog page of Input Group: icons, text, buttons and key caps in the frame of a control.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::interaction::use_toaster;
use kivact::motion::{Keyframe, Transition, looping};
use kivact::prelude::*;
use kivact::style::{Track, auto};
use kivact::ui::{
    DialogKind, button_group, button_group_text, card, input_addon, input_group, kbd,
};
use kivact::view::{OverlayAlign, Placement};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("input-group", "Input Group", "Components", include_str!("input_group.rs"))
        .description("Puts icons, text, buttons and key caps in the frame of an input or a text area.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::input_group;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "basic",
            "Basic",
            "A group without adornments looks like the input alone. In a field it takes the field's label, and is disabled and invalid with it.",
            basic,
        ))
        .example(Example::new(
            "addons",
            "With Addons",
            "start and end are beside the control, block_start and block_end above and below it. Each takes one view or a tuple.",
            with_addons,
        ))
        .example(Example::new(
            "buttons",
            "With Buttons",
            "A button in an adornment is extra small without a size of its own.",
            with_buttons,
        ))
        .example(Example::new(
            "popups",
            "With Tooltip, Dropdown, Popover",
            "Tooltips, menus and popovers attach to the buttons of the adornments.",
            with_popups,
        ))
        .example(Example::new(
            "kbd",
            "With Kbd",
            "Key caps, counts and states beside the text.",
            with_kbd,
        ))
        .example(Example::new(
            "card",
            "In Card",
            "Groups in the fields of a card.",
            in_card,
        ))
        .example(Example::new(
            "textarea",
            "Textarea",
            "A text area is a control like an input. dividers draws lines between it and the block adornments.",
            with_textarea,
        ))
}

// example: basic
fn basic() -> impl IntoView {
    let empty = || text_input(signal(String::new()));
    basic::field_group((
        field(
            "Default (No Input Group)",
            empty().placeholder("Placeholder"),
        ),
        field(
            "Input Group",
            input_group(empty().placeholder("Placeholder")),
        ),
        field(
            "Disabled",
            input_group(empty().placeholder("This field is disabled")),
        )
        .disabled(true),
        field(
            "Invalid",
            input_group(empty().placeholder("This field is invalid")),
        )
        .invalid(true),
    ))
}
// end example

// example: addons
fn with_addons() -> impl IntoView {
    let empty = || text_input(signal(String::new()));
    let info = || icon("info").style(style().margin_left(auto()));
    basic::field_group((
        field(
            "Addon (inline-start)",
            input_group(empty()).start(icon("search")),
        ),
        field(
            "Addon (inline-end)",
            input_group(empty()).end(icon("eye-off")),
        ),
        field(
            "Addon (inline-start and inline-end)",
            input_group(empty()).start(icon("mic")).end(live()),
        ),
        field(
            "Addon (block-start)",
            input_group(empty()).block_start(("First Name", info())),
        ),
        field(
            "Addon (block-end)",
            input_group(empty()).block_end(("20/240 characters", info())),
        ),
        field(
            "Multiple Icons",
            input_group(empty()).start(live()).end((
                icon("star"),
                button("Copy")
                    .icon(icon("copy"))
                    .hide_label(true)
                    .variant(ButtonVariant::Ghost)
                    .on_press(|| {
                        use_toaster().push(Toast::new("Copied to clipboard"));
                    }),
            )),
        ),
        field("Description", input_group(empty()).end(icon("info")))
            .hint("This is a description of the input group."),
        field(
            "Label",
            column((
                input_group(empty())
                    .label("Label")
                    .start(basic::label("Label")),
                input_group(empty())
                    .label("Optional")
                    .end(input_addon("(optional)")),
            ))
            .style(style().gap(8)),
        ),
    ))
}

/// A red dot on air: it pulses, unless the user asked for less motion.
fn live() -> impl IntoView {
    let frames =
        [(0.0, 1.0), (0.5, 0.5), (1.0, 1.0)].map(|(at, opacity)| Keyframe::new(at, opacity));
    let pulse = looping(1.0, 1.0, Transition::keyframes(frames, 2000), true);
    icon("radio").style(move || style().color(rgb(0xfb2c36)).opacity(pulse.get()))
}
// end example

// example: buttons
fn with_buttons() -> impl IntoView {
    let empty = || text_input(signal(String::new()));
    let square =
        |label: &'static str, name: &'static str| button(label).icon(icon(name)).hide_label(true);
    field(
        "Button",
        column((
            input_group(empty())
                .label("Default")
                .start(button("Default").variant(ButtonVariant::Ghost)),
            input_group(empty())
                .label("Outline")
                .start(button("Outline").variant(ButtonVariant::Outline)),
            input_group(empty())
                .label("Secondary")
                .start(button("Secondary").variant(ButtonVariant::Secondary)),
            input_group(empty())
                .label("Button")
                .end(button("Button").variant(ButtonVariant::Secondary)),
            input_group(empty())
                .label("Copy")
                .end(square("Copy", "copy").variant(ButtonVariant::Ghost)),
            input_group(empty())
                .label("Delete")
                .end(square("Delete", "trash").variant(ButtonVariant::Secondary)),
        ))
        .style(style().gap(8)),
    )
}
// end example

// example: popups
fn with_popups() -> impl IntoView {
    let empty = || text_input(signal(String::new()));
    let hint = "This is a description of the input group.";
    let country = signal("+1");
    let codes = ["+1", "+44", "+46"]
        .map(|code| MenuEntry::item(code, code))
        .to_vec();
    let square = |label: &'static str, name: &'static str| {
        button(label)
            .icon(icon(name))
            .hide_label(true)
            .variant(ButtonVariant::Ghost)
    };
    basic::field_group((
        field(
            "Tooltip",
            input_group(empty()).end(tooltip(
                "This is content in a tooltip.",
                square("Info", "info").style(style().border_radius(12)),
            )),
        )
        .hint(hint),
        field(
            "Dropdown",
            input_group(empty()).start(
                menu("Country code", codes)
                    .on_activate(move |code| country.set(code))
                    .placement(Placement::Below.align(OverlayAlign::Start).offset(10.0))
                    .attach(
                        button(move || country.get())
                            .end(icon("chevron-down"))
                            .variant(ButtonVariant::Ghost)
                            .style(style().color(basic::MUTED_FOREGROUND)),
                    ),
            ),
        )
        .hint(hint),
        field(
            "Popover",
            input_group(empty())
                .start((
                    dialog("Your connection is not secure.", signal(false))
                        .kind(DialogKind::Popover)
                        .placement(Placement::Below.align(OverlayAlign::Start))
                        .description("You should not enter any sensitive information on this site.")
                        .attach(square("Security", "info").variant(ButtonVariant::Secondary)),
                    text("https://").style(style().margin_left(-4)),
                ))
                .end(square("Favorite", "star").on_press(|| {
                    use_toaster().push(Toast::new("Added to favorites"));
                })),
        )
        .hint(hint),
        field(
            "Button Group",
            button_group(
                "Button Group",
                (
                    button_group_text("https://"),
                    input_group(empty()).label("Address").end(icon("info")),
                    button_group_text(".com"),
                ),
            )
            .style(style().width(pct(100))),
        )
        .hint(hint),
    ))
}
// end example

// example: kbd
fn with_kbd() -> impl IntoView {
    let empty = || text_input(signal(String::new()));
    let named = |label: &'static str| {
        field(
            label,
            input_group(empty().placeholder(label))
                .label(label)
                .end(icon("info")),
        )
    };
    let free = row(icon("check").style(style().size(12, 12).color(Color::WHITE))).style(
        style()
            .size(16, 16)
            .align_items(Align::Center)
            .justify_content(Justify::Center)
            .border_radius(8)
            .background(rgb(0x00c950)),
    );
    basic::field_group((
        field(
            "Input Group with Kbd",
            column((
                input_group(empty()).label("Key before").start(kbd("⌘K")),
                input_group(empty()).label("Key after").end(kbd("⌘K")),
                input_group(empty().placeholder("Search for Apps..."))
                    .label("Apps")
                    .end(("Ask AI", kbd("Tab"))),
                input_group(empty().placeholder("Type to search..."))
                    .label("Search")
                    .start(icon("sparkles"))
                    .end(basic::kbd_group((kbd("Ctrl"), kbd("C")))),
            ))
            .style(style().gap(8)),
        ),
        field(
            "Username",
            input_group(text_input(signal("shadcn".to_string()))).end(free),
        )
        .hint("This username is available."),
        input_group(empty().placeholder("Search documentation..."))
            .label("Documentation")
            .start(icon("search"))
            .end("12 results"),
        input_group(empty().placeholder("Search documentation..."))
            .label("Disabled documentation")
            .start(icon("search"))
            .end("Disabled")
            .disabled(true),
        grid((named("First Name"), named("Last Name"))).style(
            style()
                .grid_template_columns((Track::fr(1), Track::fr(1)))
                .gap(16),
        ),
        field(
            "Loading (\"data-disabled=\"true\")",
            input_group(text_input(signal("shadcn".to_string())))
                .label("Loading")
                .end(kivact::ui::spinner()),
        )
        .hint("This is a description of the input group.")
        .disabled(true),
    ))
}
// end example

// example: card
fn in_card() -> impl IntoView {
    let empty = || text_input(signal(String::new()));
    card(basic::field_group((
        field(
            "Email Address",
            input_group(empty().placeholder("you@example.com")).end(icon("mail")),
        ),
        field(
            "Website URL",
            input_group(empty().placeholder("example.com"))
                .start("https://")
                .end(icon("external-link")),
        ),
        field(
            "Feedback & Comments",
            input_group(
                text_area(signal(String::new()))
                    .placeholder("Share your thoughts...")
                    .style(style().min_height(100)),
            )
            .block_end("0/500 characters"),
        ),
    )))
    .header(
        basic::card_header("Card with Input Group")
            .description("This is a card with an input group."),
    )
    .footer(
        row((
            button("Cancel").variant(ButtonVariant::Outline),
            button("Submit"),
        ))
        .style(style().flex_grow(1).gap(8).justify_content(Justify::End)),
    )
    .style(style().width(pct(100)))
}
// end example

// example: textarea
fn with_textarea() -> impl IntoView {
    let empty = || text_area(signal(String::new())).placeholder("Enter your text here...");
    let hint = "This is a description of the input group.";
    let to_end = || style().margin_left(auto());
    basic::field_group((
        field("Default Textarea (No Input Group)", empty()),
        field("Input Group", input_group(empty())).hint(hint),
        field("Invalid", input_group(empty()))
            .hint(hint)
            .invalid(true),
        field("Disabled", input_group(empty()))
            .hint(hint)
            .disabled(true),
        field(
            "Addon (block-start)",
            input_group(text_area(signal(String::new())))
                .block_start(("Ask, Search or Chat...", icon("info").style(to_end()))),
        )
        .hint(hint),
        field(
            "Addon (block-end)",
            input_group(empty()).block_end((
                "0/280 characters",
                button("Send")
                    .icon(icon("arrow-up"))
                    .hide_label(true)
                    .style(to_end().border_radius(12)),
            )),
        ),
        field(
            "Addon (Buttons)",
            input_group(
                text_area(signal(String::new()))
                    .placeholder("Share your thoughts...")
                    .style(style().min_height(120)),
            )
            .block_end((
                button("Cancel")
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Medium)
                    .style(to_end()),
                button("Post Comment").size(ControlSize::Medium),
            )),
        ),
        field("Code Editor", code_editor()),
    ))
}

fn code_editor() -> impl Element {
    let tool = |label: &'static str, name: &'static str| {
        button(label)
            .icon(icon(name))
            .hide_label(true)
            .variant(ButtonVariant::Ghost)
    };
    let name = row((icon("code"), "script.js")).style(
        style()
            .gap(8)
            .align_items(Align::Center)
            .font_family("\"Geist Mono\", monospace"),
    );
    input_group(
        text_area(signal(String::new()))
            .placeholder("console.log('Hello, world!');")
            .style(style().min_height(300).padding_y(12)),
    )
    .block_start((
        name,
        tool("Run again", "refresh-cw").style(style().margin_left(auto())),
        tool("Copy", "copy"),
    ))
    .block_end((
        "Line 1, Column 1",
        text("JavaScript").style(style().margin_left(auto())),
    ))
    .dividers(true)
}
// end example
