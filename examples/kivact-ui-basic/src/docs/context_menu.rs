//! Catalog page of Context Menu: a list of actions at the pointer.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;

use kivact::view::Placement;
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    let page = Page::new("context-menu", "Context Menu", "Components", include_str!("context_menu.rs"))
        .description("A menu that a right click or the context-menu key opens at the pointer. It is a menu attached to its target with attach_context.")
        .usage("use kivact::prelude::*;")
        .align(PreviewAlign::Fill)
        .example(
            Example::new(
                "basic",
                "Basic",
                "attach_context takes the area that opens the menu.",
                basic_menu,
            ),
        )
        .example(
            Example::new(
                "icons",
                "With Icons",
                "The rows are those of every menu: with_icon puts an icon before the label.",
                icons,
            ),
        )
        .example(
            Example::new(
                "sides",
                "With Sides",
                "placement is the side of the pointer the menu opens on.",
                sides,
            ).wide(),
        )
        .example(
            Example::new(
                "shortcuts",
                "With Shortcuts",
                "with_shortcut shows a key combination at the end of a row.",
                shortcuts,
            ),
        )
        .example(
            Example::new(
                "submenu",
                "With Submenu",
                "A submenu entry holds its own rows.",
                submenu,
            ),
        );
    more(page)
}

/// The second half of the examples.
fn more(page: Page) -> Page {
    page.example(Example::new(
        "groups",
        "With Groups, Labels & Separators",
        "A heading names the rows after it; a separator divides them.",
        groups,
    ))
    .example(Example::new(
        "checkboxes",
        "With Checkboxes",
        "A checkbox entry shows a state of yours; on_activate changes it.",
        checkboxes,
    ))
    .example(Example::new(
        "radio",
        "With Radio Group",
        "Radio entries show one choice of several; a menu can hold several choices.",
        radio,
    ))
    .example(Example::new(
        "destructive",
        "With Destructive Items",
        "destructive(true) marks the row in the destructive color.",
        destructive,
    ))
    .example(Example::new(
        "dialog",
        "In Dialog",
        "A context menu works in a dialog.",
        in_dialog,
    ))
    .example(Example::new(
        "inset",
        "With Inset",
        "inset(true) lines a row without an icon up with the rows that have one.",
        inset,
    ))
}

// example: basic
/// The bordered area that opens the menus on this page.
fn area() -> impl Element {
    row(text("Right click here"))
        .name("Right click here")
        .focusable(true)
        .style(
            style()
                .aspect_ratio(4)
                .width(pct(100))
                .align_items(Align::Center)
                .justify_content(Justify::Center)
                .border(1, basic::BORDER)
                .border_radius(10)
                .font_size(14)
                .line_height(20.0 / 14.0),
        )
}

fn basic_menu() -> impl IntoView {
    menu(
        "Page",
        vec![
            MenuEntry::item("back", "Back"),
            MenuEntry::item("forward", "Forward").disabled(true),
            MenuEntry::item("reload", "Reload"),
        ],
    )
    .on_activate(|_: &'static str| ())
    .attach_context(area())
}
// end example

// example: icons
fn icons() -> impl IntoView {
    menu(
        "Edit",
        vec![
            MenuEntry::item("copy", "Copy").with_icon("copy"),
            MenuEntry::item("cut", "Cut").with_icon("scissors"),
            MenuEntry::item("paste", "Paste").with_icon("clipboard-paste"),
            MenuEntry::separator(),
            MenuEntry::item("delete", "Delete")
                .with_icon("trash")
                .destructive(true),
        ],
    )
    .attach_context(area())
}
// end example

// example: sides
fn sides() -> impl IntoView {
    let sides = [
        ("Inline Start", Placement::Start),
        ("Left", Placement::Start),
        ("Top", Placement::Above),
        ("Bottom", Placement::Below),
        ("Right", Placement::End),
        ("Inline End", Placement::End),
    ];
    let areas = sides.map(|(label, side)| {
        let area = row(text(label)).name(label).focusable(true).style(
            style()
                .min_width(136)
                .align_items(Align::Center)
                .justify_content(Justify::Center)
                .padding(16)
                .border(1, basic::BORDER)
                .border_radius(10)
                .font_size(14)
                .line_height(20.0 / 14.0),
        );
        menu(
            label,
            vec![
                MenuEntry::item("back", "Back"),
                MenuEntry::item("forward", "Forward"),
                MenuEntry::item("reload", "Reload"),
            ],
        )
        .placement(side)
        .attach_context(area)
    });
    row(Vec::from(areas)).style(
        style()
            .width(pct(100))
            .flex_wrap(true)
            .justify_content(Justify::Center)
            .gap(8),
    )
}
// end example

// example: shortcuts
fn shortcuts() -> impl IntoView {
    menu(
        "Page",
        vec![
            MenuEntry::item("back", "Back").with_shortcut("⌘["),
            MenuEntry::item("forward", "Forward")
                .with_shortcut("⌘]")
                .disabled(true),
            MenuEntry::item("reload", "Reload").with_shortcut("⌘R"),
            MenuEntry::separator(),
            MenuEntry::item("save", "Save").with_shortcut("⌘S"),
            MenuEntry::item("save-as", "Save As...").with_shortcut("⇧⌘S"),
        ],
    )
    .attach_context(area())
}
// end example

// example: submenu
fn submenu() -> impl IntoView {
    menu(
        "Page",
        vec![
            MenuEntry::item("copy", "Copy").with_shortcut("⌘C"),
            MenuEntry::item("cut", "Cut").with_shortcut("⌘X"),
            MenuEntry::submenu(
                "more",
                "More Tools",
                vec![
                    MenuEntry::item("save", "Save Page..."),
                    MenuEntry::item("create", "Create Shortcut..."),
                    MenuEntry::item("name", "Name Window..."),
                    MenuEntry::separator(),
                    MenuEntry::item("developer", "Developer Tools"),
                    MenuEntry::separator(),
                    MenuEntry::item("delete", "Delete").destructive(true),
                ],
            ),
        ],
    )
    .attach_context(area())
}
// end example

// example: groups
fn groups() -> impl IntoView {
    menu(
        "Document",
        vec![
            MenuEntry::heading("File"),
            MenuEntry::item("new", "New File").with_shortcut("⌘N"),
            MenuEntry::item("open", "Open File").with_shortcut("⌘O"),
            MenuEntry::item("save", "Save").with_shortcut("⌘S"),
            MenuEntry::separator(),
            MenuEntry::heading("Edit"),
            MenuEntry::item("undo", "Undo").with_shortcut("⌘Z"),
            MenuEntry::item("redo", "Redo").with_shortcut("⇧⌘Z"),
            MenuEntry::separator(),
            MenuEntry::item("cut", "Cut").with_shortcut("⌘X"),
            MenuEntry::item("copy", "Copy").with_shortcut("⌘C"),
            MenuEntry::item("paste", "Paste").with_shortcut("⌘V"),
            MenuEntry::separator(),
            MenuEntry::item("delete", "Delete")
                .with_shortcut("⌫")
                .destructive(true),
        ],
    )
    .attach_context(area())
}
// end example

// example: checkboxes
fn checkboxes() -> impl IntoView {
    let shown = signal(vec!["bookmarks", "developer"]);
    let entries = move || {
        let check = |key, label| {
            MenuEntry::checkbox(key, label, shown.with(|keys| keys.contains(&key))).keep_open(true)
        };
        vec![
            check("bookmarks", "Show Bookmarks Bar"),
            check("urls", "Show Full URLs"),
            check("developer", "Show Developer Tools"),
        ]
    };
    menu("View", entries)
        .on_activate(move |key| shown.update(|keys| toggle(keys, key)))
        .attach_context(area())
}

/// Adds `key` to `keys`, or removes it.
fn toggle(keys: &mut Vec<&'static str>, key: &'static str) {
    if keys.contains(&key) {
        keys.retain(|other| *other != key);
    } else {
        keys.push(key);
    }
}
// end example

// example: radio
/// The chosen row of each group.
#[derive(Clone, PartialEq)]
struct Settings {
    person: &'static str,
    theme: &'static str,
}

fn radio() -> impl IntoView {
    let chosen = signal(Settings {
        person: "pedro",
        theme: "light",
    });
    let entries = move || {
        let person = |key, label| {
            MenuEntry::radio(key, label, chosen.with(|chosen| chosen.person == key)).keep_open(true)
        };
        let mode = |key, label| {
            MenuEntry::radio(key, label, chosen.with(|chosen| chosen.theme == key)).keep_open(true)
        };
        vec![
            MenuEntry::heading("People"),
            person("pedro", "Pedro Duarte"),
            person("colm", "Colm Tuite"),
            MenuEntry::separator(),
            MenuEntry::heading("Theme"),
            mode("light", "Light"),
            mode("dark", "Dark"),
            mode("system", "System"),
        ]
    };
    menu("Settings", entries)
        .on_activate(move |key: &'static str| {
            chosen.update(|chosen| match key {
                "pedro" | "colm" => chosen.person = key,
                _ => chosen.theme = key,
            })
        })
        .attach_context(area())
}
// end example

// example: destructive
fn destructive() -> impl IntoView {
    menu(
        "Item",
        vec![
            MenuEntry::item("edit", "Edit").with_icon("pencil"),
            MenuEntry::item("share", "Share").with_icon("share"),
            MenuEntry::separator(),
            MenuEntry::item("archive", "Archive").with_icon("archive"),
            MenuEntry::item("delete", "Delete")
                .with_icon("trash")
                .destructive(true),
        ],
    )
    .attach_context(area())
}
// end example

// example: dialog
fn in_dialog() -> impl IntoView {
    let open = signal(false);
    let entries = || {
        vec![
            MenuEntry::item("copy", "Copy").with_icon("copy"),
            MenuEntry::item("cut", "Cut").with_icon("scissors"),
            MenuEntry::item("paste", "Paste").with_icon("clipboard-paste"),
            MenuEntry::separator(),
            MenuEntry::submenu(
                "more",
                "More Options",
                vec![
                    MenuEntry::item("save", "Save Page..."),
                    MenuEntry::item("create", "Create Shortcut..."),
                    MenuEntry::item("name", "Name Window..."),
                    MenuEntry::separator(),
                    MenuEntry::item("developer", "Developer Tools"),
                ],
            ),
            MenuEntry::separator(),
            MenuEntry::item("delete", "Delete")
                .with_icon("trash")
                .destructive(true),
        ]
    };
    dialog("Context Menu Example", open)
        .description("Right click on the area below to see the context menu.")
        .content(move || menu("Edit", entries()).attach_context(area()))
        .attach(button("Open Dialog").variant(ButtonVariant::Outline))
}
// end example

// example: inset
/// What is switched on in the menu.
#[derive(Clone, PartialEq)]
struct Shown {
    parts: Vec<&'static str>,
    theme: &'static str,
}

fn inset() -> impl IntoView {
    let shown = signal(Shown {
        parts: vec!["bookmarks"],
        theme: "system",
    });
    let entries = move || {
        let check = |key, label| {
            MenuEntry::checkbox(key, label, shown.with(|shown| shown.parts.contains(&key)))
                .keep_open(true)
                .inset(true)
        };
        let mode = |key, label| {
            MenuEntry::radio(key, label, shown.with(|shown| shown.theme == key))
                .keep_open(true)
                .inset(true)
        };
        vec![
            MenuEntry::heading("Actions"),
            MenuEntry::item("copy", "Copy").with_icon("copy"),
            MenuEntry::item("cut", "Cut").with_icon("scissors"),
            MenuEntry::item("paste", "Paste").inset(true),
            MenuEntry::separator(),
            MenuEntry::heading("Appearance").inset(true),
            check("bookmarks", "Bookmarks"),
            check("urls", "Full URLs"),
            MenuEntry::separator(),
            MenuEntry::heading("Theme").inset(true),
            mode("light", "Light"),
            mode("dark", "Dark"),
            mode("system", "System"),
            MenuEntry::separator(),
            MenuEntry::submenu(
                "more",
                "More Options",
                vec![
                    MenuEntry::item("save", "Save Page..."),
                    MenuEntry::item("create", "Create Shortcut..."),
                ],
            )
            .inset(true),
        ]
    };
    menu("Page", entries)
        .width(176)
        .on_activate(move |key: &'static str| {
            shown.update(|shown| match key {
                "bookmarks" | "urls" => toggle(&mut shown.parts, key),
                "light" | "dark" | "system" => shown.theme = key,
                _ => {}
            })
        })
        .attach_context(area())
}
// end example
