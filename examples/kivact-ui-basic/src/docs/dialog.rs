//! Catalog page of Dialog: forms, scrolling content, footers and a settings window.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::platform::window_size;
use kivact::prelude::*;
use kivact::style::ScrollbarWidth;
use kivact::ui::{FieldOrientation, FieldVariant, dialog_close, input_group};
use kivact::view::{OverlayAlign, Placement};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("dialog", "Dialog", "Components", include_str!("dialog.rs"))
        .description("A window over the page, which is out of reach until it closes.")
        .usage("use kivact::prelude::*;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "form",
            "With Form",
            "attach opens the dialog from a button. content and footer are built each time it opens, and dialog_close closes the dialog it stands in.",
            with_form,
        ).centered())
        .example(Example::new(
            "scrollable",
            "Scrollable Content",
            "The content scrolls when it is too long; the header stays.",
            scrollable_content,
        ).centered())
        .example(Example::new(
            "sticky-footer",
            "With Sticky Footer",
            "The footer stays too.",
            sticky_footer,
        ).centered())
        .example(Example::new(
            "no-close-button",
            "No Close Button",
            "closable(false) leaves the button in the corner out. Escape and a press outside still close the dialog.",
            no_close_button,
        ).centered())
        .example(Example::new(
            "chat-settings",
            "Chat Settings",
            "A window of settings with tabs, fields and selects.",
            chat_settings,
        ).centered())
}

// example: form
fn with_form() -> impl IntoView {
    let name = signal("Pedro Duarte".to_owned());
    let username = signal("@peduarte".to_owned());
    let edit = dialog("Edit profile", signal(false))
        .description("Make changes to your profile here. Click save when you're done. Your profile will be updated immediately.")
        .content(move || {
            basic::field_group((
                field("Name", text_input(name)),
                field("Username", text_input(username)),
            ))
        })
        .footer(|| {
            (
                dialog_close("Cancel"),
                dialog_close("Save changes").variant(ButtonVariant::Primary),
            )
        });
    edit.attach(button("Edit Profile").variant(ButtonVariant::Outline))
}
// end example

// example: scrollable
fn scrollable_content() -> impl IntoView {
    let long = dialog("Scrollable Content", signal(false))
        .description("This is a dialog with scrollable content.")
        .content(paragraphs);
    long.attach(button("Scrollable Content").variant(ButtonVariant::Outline))
}

/// Ten paragraphs in at most 70% of the window's height.
fn paragraphs() -> impl IntoView {
    let line = || {
        text("Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.")
            .style(style().margin_bottom(8))
    };
    let window = window_size();
    scroll(column((0..10).map(|_| line()).collect::<Vec<_>>())).style(move || {
        style()
            .max_height(window.get().height * 0.7)
            .scrollbar_width(ScrollbarWidth::None)
    })
}
// end example

// example: sticky-footer
fn sticky_footer() -> impl IntoView {
    let long = dialog("Scrollable Content", signal(false))
        .description("This is a dialog with scrollable content.")
        .content(paragraphs)
        .footer(|| dialog_close("Close"));
    long.attach(button("Sticky Footer").variant(ButtonVariant::Outline))
}
// end example

// example: no-close-button
fn no_close_button() -> impl IntoView {
    let plain = dialog("No Close Button", signal(false))
        .description("This dialog doesn't have a close button in the top-right corner.")
        .closable(false)
        .footer(|| dialog_close("Close"));
    plain.attach(button("No Close Button").variant(ButtonVariant::Outline))
}
// end example

// example: chat-settings
fn chat_settings() -> impl IntoView {
    let tab = signal("general");
    let settings = dialog("Chat Settings", signal(false))
        .description("Customize your chat settings: theme, accent color, spoken language, voice, personality, and custom instructions.")
        .style(style().min_width(448))
        .content(move || {
            let pages = vec![
                ListItem::new("general", "General"),
                ListItem::new("notifications", "Notifications"),
                ListItem::new("personalization", "Personalization"),
                ListItem::new("security", "Security"),
            ];
            tabs("Settings", pages, tab).content(|page| {
                let fields = match page {
                    "general" => general().into_view(),
                    "notifications" => notifications().into_view(),
                    "personalization" => personalization().into_view(),
                    _ => security().into_view(),
                };
                column(fields).style(
                    style()
                        .min_height(450)
                        .padding(16)
                        .border(1, basic::BORDER),
                )
            })
        });
    settings.attach(button("Chat Settings").variant(ButtonVariant::Outline))
}

fn general() -> impl IntoView {
    let choice = |label: &'static str, options: &[&'static str], chosen: &'static str| {
        let options = options.iter().map(|&name| ListItem::new(name, name));
        select(options.collect::<Vec<_>>(), signal(Some(chosen)))
            .label(label)
            .placement(Placement::Below.align(OverlayAlign::End))
            .style(style().min_width(125))
    };
    let themes = ["Light", "Dark", "System"];
    let accents = ["Default", "Red", "Blue", "Green", "Purple", "Pink"];
    let languages = [
        "Auto",
        "English",
        "Spanish",
        "French",
        "German",
        "Italian",
        "Portuguese",
        "Russian",
        "Chinese",
        "Japanese",
        "Korean",
        "Arabic",
        "Hindi",
        "Bengali",
        "Telugu",
        "Marathi",
        "Kannada",
        "Malayalam",
    ];
    let voices = [
        "Samantha", "Alex", "Fred", "Victoria", "Tom", "Karen", "Sam", "Daniel",
    ];
    basic::field_group((
        field("Theme", choice("Theme", &themes, "System"))
            .orientation(FieldOrientation::Horizontal),
        basic::field_separator(),
        field("Accent Color", choice("Accent Color", &accents, "Default"))
            .orientation(FieldOrientation::Horizontal),
        basic::field_separator(),
        field("Spoken Language", choice("Spoken Language", &languages, "English"))
            .hint("For best results, select the language you mainly speak. If it's not listed, it may still be supported via auto-detection.")
            .orientation(FieldOrientation::Responsive),
        basic::field_separator(),
        field("Voice", choice("Voice", &voices, "Samantha"))
            .orientation(FieldOrientation::Horizontal),
    ))
}

fn notifications() -> impl IntoView {
    basic::field_group((
        basic::field_set(basic::choice_group(
            checkbox("Push notifications", signal(true)).disabled(true),
        ))
            .legend("Responses")
            .variant(basic::FieldLegendVariant::Label)
            .description("Get notified when ChatGPT responds to requests that take time, like research or image generation."),
        basic::field_separator(),
        basic::field_set(
            basic::choice_group((
                checkbox("Push notifications", signal(false)),
                checkbox("Email notifications", signal(false)),
            )),
        )
        .legend("Tasks")
        .variant(basic::FieldLegendVariant::Label)
        .description("Get notified when tasks you've created have updates. Manage tasks"),
    ))
}

fn personalization() -> impl IntoView {
    let customize = signal(true);
    let help = tooltip(
        "Used to identify you in the chat.",
        button("About the nickname")
            .icon(icon("info"))
            .hide_label(true),
    )
    .shortcut("N");
    basic::field_group((
        field(
            "Nickname",
            input_group(text_input(signal(String::new())).placeholder("Broski")).label("Nickname")
            .end(help),
        )
        .orientation(FieldOrientation::Responsive),
        basic::field_separator(),
        field(
            "More about you",
            text_area(signal(String::new()))
                .placeholder("I'm a software engineer...")
                .style(style().min_height(120)),
        )
        .hint("Tell us more about yourself. This will be used to help us personalize your experience.")
        .hint_above(true),
        basic::field_separator(),
        field("Enable customizations", switch("Enable customizations", customize))
            .hint("Enable customizations to make ChatGPT more personalized.")
            .orientation(FieldOrientation::Horizontal)
            .variant(FieldVariant::Card)
            .selected(customize),
    ))
}

fn security() -> impl IntoView {
    let log_out = |label: &'static str| {
        button(label)
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Small)
    };
    let two_factor = signal(false);
    basic::field_group((
        field("Multi-factor authentication", switch("Multi-factor authentication", two_factor))
            .hint("Enable multi-factor authentication to secure your account. If you do not have a two-factor authentication device, you can use a one-time code sent to your email.")
            .orientation(FieldOrientation::Horizontal),
        basic::field_separator(),
        field("Log out", log_out("Log Out"))
            .hint("Log out of your account on this device.")
            .orientation(FieldOrientation::Horizontal),
        basic::field_separator(),
        field("Log out of all devices", log_out("Log Out All"))
            .hint("This will log you out of all devices, including the current session. It may take up to 30 minutes for the changes to take effect.")
            .orientation(FieldOrientation::Horizontal),
    ))
}
// end example
