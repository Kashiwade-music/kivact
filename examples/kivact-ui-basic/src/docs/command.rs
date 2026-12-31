//! Catalog page of Command: a searchable list of commands, in the page and in a dialog.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::interaction::Command;
use kivact::prelude::*;
use kivact::ui::{card, command_palette};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("command", "Command", "Components", include_str!("command.rs"))
        .description("A list of commands that narrows as you type. The arrow keys move, and Enter or a click runs the command.")
        .usage("use kivact::interaction::Command;\nuse kivact::prelude::*;\nuse kivact::ui::command_palette;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "inline",
            "Inline",
            "command_palette is a part of the page. Commands given the same with_group are listed under its heading; with_hint shows the shortcut.",
            inline,
        ))
        .example(Example::new(
            "basic",
            "Basic",
            "open shows the list in a dialog instead. Running a command closes it. title and description are for assistive technology, and closable adds a close button.",
            basic_dialog,
        ))
        .example(Example::new(
            "shortcuts",
            "With Shortcuts",
            "A hint names a shortcut; binding the keys is the application's.",
            with_shortcuts,
        ))
        .example(Example::new(
            "groups",
            "With Groups",
            "A line stands between two groups.",
            with_groups,
        ))
        .example(Example::new(
            "many",
            "Many Groups & Items",
            "A long list scrolls and keeps the active command in view.",
            many_items,
        ))
        .example(Example::new(
            "result",
            "Chosen Command",
            "on_activate receives the key of the command. checked marks the one in effect, and footer adds a line under the list.",
            chosen_command,
        ))
}

// example: inline
fn inline() -> impl IntoView {
    let list = command_palette([suggestions(), settings()].concat());
    card(list)
        .flush(true)
        .gap(0.0)
        .style(style().width(pct(100)))
}
// end example

// example: basic
fn basic_dialog() -> impl IntoView {
    in_dialog(vec![
        Command::new("calendar", "Calendar").with_group("Suggestions"),
        Command::new("emoji", "Search Emoji").with_group("Suggestions"),
        Command::new("calculator", "Calculator").with_group("Suggestions"),
    ])
}

/// A button that opens `commands` in a dialog with a name of its own.
fn in_dialog(commands: Vec<Command<&'static str>>) -> impl IntoView {
    let open = signal(false);
    column((
        button("Open Menu")
            .variant(ButtonVariant::Outline)
            .on_press(move || open.set(true)),
        command_palette(commands)
            .title("Command Palette")
            .description("Search for a command to run...")
            .closable(true)
            .open(open),
    ))
    .style(style().align_items(Align::Start))
}
// end example

// example: shortcuts
fn with_shortcuts() -> impl IntoView {
    in_dialog(settings())
}
// end example

// example: groups
fn with_groups() -> impl IntoView {
    in_dialog([suggestions(), settings()].concat())
}

fn suggestions() -> Vec<Command<&'static str>> {
    [
        ("calendar", "Calendar", "calendar"),
        ("emoji", "Search Emoji", "smile"),
        ("calculator", "Calculator", "calculator"),
    ]
    .map(|(key, label, icon)| {
        Command::new(key, label)
            .with_group("Suggestions")
            .with_icon(icon)
    })
    .to_vec()
}

fn settings() -> Vec<Command<&'static str>> {
    [
        ("profile", "Profile", "user", "⌘P"),
        ("billing", "Billing", "credit-card", "⌘B"),
        ("settings", "Settings", "settings", "⌘S"),
    ]
    .map(|(key, label, icon, keys)| {
        Command::new(key, label)
            .with_group("Settings")
            .with_icon(icon)
            .with_hint(keys)
    })
    .to_vec()
}
// end example

// example: many
fn many_items() -> impl IntoView {
    /// Label, icon and shortcut (none when empty).
    type Row = (&'static str, &'static str, &'static str);
    let group = |name: &'static str, rows: &[Row]| {
        rows.iter()
            .map(|&(label, icon, keys)| {
                let command = Command::new((name, label), label)
                    .with_group(name)
                    .with_icon(icon);
                if keys.is_empty() {
                    command
                } else {
                    command.with_hint(keys)
                }
            })
            .collect::<Vec<_>>()
    };
    let commands = [
        group(
            "Navigation",
            &[
                ("Home", "house", "⌘H"),
                ("Inbox", "inbox", "⌘I"),
                ("Documents", "file-text", "⌘D"),
                ("Folders", "folder", "⌘F"),
            ],
        ),
        group(
            "Actions",
            &[
                ("New File", "plus", "⌘N"),
                ("New Folder", "folder-plus", "⇧⌘N"),
                ("Copy", "copy", "⌘C"),
                ("Cut", "scissors", "⌘X"),
                ("Paste", "clipboard-paste", "⌘V"),
                ("Delete", "trash", "⌫"),
            ],
        ),
        group(
            "View",
            &[
                ("Grid View", "layout-grid", ""),
                ("List View", "list", ""),
                ("Zoom In", "zoom-in", "⌘+"),
                ("Zoom Out", "zoom-out", "⌘-"),
            ],
        ),
        group(
            "Account",
            &[
                ("Profile", "user", "⌘P"),
                ("Billing", "credit-card", "⌘B"),
                ("Settings", "settings", "⌘S"),
                ("Notifications", "bell", ""),
                ("Help & Support", "circle-question-mark", ""),
            ],
        ),
        group(
            "Tools",
            &[
                ("Calculator", "calculator", ""),
                ("Calendar", "calendar", ""),
                ("Image Editor", "image", ""),
                ("Code Editor", "code", ""),
            ],
        ),
    ]
    .concat();
    let open = signal(false);
    column((
        button("Open Menu")
            .variant(ButtonVariant::Outline)
            .on_press(move || open.set(true)),
        command_palette(commands).open(open),
    ))
    .style(style().align_items(Align::Start))
}
// end example

// example: result
fn chosen_command() -> impl IntoView {
    let open = signal(false);
    let theme = signal("light");
    let commands = move || {
        [("light", "Light", "sun"), ("dark", "Dark", "moon")]
            .map(|(key, label, icon)| {
                Command::new(key, label)
                    .with_group("Theme")
                    .with_icon(icon)
                    .checked(theme.get() == key)
            })
            .to_vec()
    };
    column((
        button("Choose Theme")
            .variant(ButtonVariant::Outline)
            .on_press(move || open.set(true)),
        basic::muted(move || format!("Theme: {}", theme.get())),
        command_palette(commands)
            .open(open)
            .placeholder("Search themes...")
            .footer(|| "Enter to choose, Esc to close")
            .on_activate(move |key| theme.set(key)),
    ))
    .style(style().gap(16).align_items(Align::Start))
}
// end example
