//! Catalog page of Menubar: a row of menus, as at the top of a desktop window.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::{Menu, menubar};
use kivact::view::Placement;

pub(crate) fn page() -> Page {
    Page::new("menubar", "Menubar", "Components", include_str!("menubar.rs"))
        .description("A row of menus, as at the top of a desktop window. menubar takes the same menus that menu draws on its own.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::menubar;")
        .align(PreviewAlign::Fill)
        .example(Example::new("basic", "Basic", "menubar takes menus; each has its own title, rows and on_activate. The arrow keys move between the titles, and the open menu moves with them.", basic_bar))
        .example(Example::new("submenu", "With Submenu", "A submenu entry holds its own rows.", submenu))
        .example(Example::new("sides", "Sides", "Each menu has its own placement.", sides).wide())
        .example(Example::new("checkboxes", "With Checkboxes", "The check marks of a menu bar stand at the start of the row; inset(true) lines other rows up with them.", checkboxes))
        .example(Example::new("radio", "With Radio", "Radio entries show one choice of several.", radio))
        .example(Example::new("icons", "With Icons", "with_icon puts an icon before the label.", icons))
        .example(Example::new("shortcuts", "With Shortcuts", "with_shortcut shows a key combination at the end of a row.", shortcuts))
        .example(Example::new("format", "Format", "Commands and states in the menus of an editor.", format_bar))
        .example(Example::new("insert", "Insert", "A submenu entry can have an icon as well.", insert))
        .example(Example::new("destructive", "Destructive", "destructive(true) marks the row in the destructive color.", destructive))
        .example(Example::new("dialog", "In Dialog", "A menu bar works in a dialog.", in_dialog))
        .example(Example::new("inset", "With Inset", "inset(true) lines headings and rows up with the rows that have a mark or an icon.", inset))
}

// example: basic
fn basic_bar() -> impl IntoView {
    let run = |_: &'static str| ();
    menubar([
        menu(
            "File",
            vec![
                MenuEntry::item("tab", "New Tab").with_shortcut("⌘T"),
                MenuEntry::item("window", "New Window").with_shortcut("⌘N"),
                MenuEntry::item("incognito", "New Incognito Window").disabled(true),
                MenuEntry::separator(),
                MenuEntry::item("print", "Print...").with_shortcut("⌘P"),
            ],
        )
        .on_activate(run),
        menu(
            "Edit",
            vec![
                MenuEntry::item("undo", "Undo").with_shortcut("⌘Z"),
                MenuEntry::item("redo", "Redo").with_shortcut("⇧⌘Z"),
                MenuEntry::separator(),
                MenuEntry::item("cut", "Cut"),
                MenuEntry::item("copy", "Copy"),
                MenuEntry::item("paste", "Paste"),
            ],
        )
        .on_activate(run),
    ])
    .style(style().width(pct(100)))
}
// end example

// example: submenu
fn submenu() -> impl IntoView {
    menubar([
        menu(
            "File",
            vec![
                MenuEntry::submenu(
                    "share",
                    "Share",
                    vec![
                        MenuEntry::item("email", "Email link"),
                        MenuEntry::item("messages", "Messages"),
                        MenuEntry::item("notes", "Notes"),
                    ],
                ),
                MenuEntry::separator(),
                MenuEntry::item("print", "Print...").with_shortcut("⌘P"),
            ],
        ),
        menu(
            "Edit",
            vec![
                MenuEntry::item("undo", "Undo").with_shortcut("⌘Z"),
                MenuEntry::item("redo", "Redo").with_shortcut("⇧⌘Z"),
                MenuEntry::separator(),
                MenuEntry::submenu(
                    "find",
                    "Find",
                    vec![
                        MenuEntry::item("find-text", "Find..."),
                        MenuEntry::item("next", "Find Next"),
                        MenuEntry::item("previous", "Find Previous"),
                    ],
                ),
                MenuEntry::separator(),
                MenuEntry::item("cut", "Cut"),
                MenuEntry::item("copy", "Copy"),
                MenuEntry::item("paste", "Paste"),
            ],
        ),
    ])
    .style(style().width(pct(100)))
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
    let bars = sides.map(|(label, side)| {
        menubar([menu(
            label,
            vec![
                MenuEntry::item("tab", "New Tab"),
                MenuEntry::item("window", "New Window"),
                MenuEntry::item("incognito", "New Incognito Window"),
            ],
        )
        .placement(side)])
        .into_view()
    });
    row(Vec::from(bars)).style(
        style()
            .width(pct(100))
            .flex_wrap(true)
            .justify_content(Justify::Center)
            .gap(8),
    )
}
// end example

// example: checkboxes
fn checkboxes() -> impl IntoView {
    let on = signal(vec!["urls", "strike"]);
    let choose = move |key| on.update(|keys| toggle(keys, key));
    let check = move |key, label| {
        MenuEntry::checkbox(key, label, on.with(|keys| keys.contains(&key))).keep_open(true)
    };
    menubar([
        menu("View", move || {
            vec![
                check("bookmarks", "Always Show Bookmarks Bar"),
                check("urls", "Always Show Full URLs"),
                MenuEntry::separator(),
                MenuEntry::item("reload", "Reload")
                    .with_shortcut("⌘R")
                    .inset(true),
                MenuEntry::item("force", "Force Reload")
                    .with_shortcut("⇧⌘R")
                    .disabled(true)
                    .inset(true),
            ]
        })
        .width(256)
        .on_activate(choose),
        menu("Format", move || {
            vec![
                check("strike", "Strikethrough"),
                check("code", "Code"),
                check("superscript", "Superscript"),
            ]
        })
        .on_activate(choose),
    ])
    .style(style().width(pct(100)))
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
fn radio() -> impl IntoView {
    menubar([profiles(), themes()]).style(style().width(pct(100)))
}

fn profiles() -> Menu<&'static str> {
    let user = signal("benoit");
    let person = move |key, label| MenuEntry::radio(key, label, user.get() == key).keep_open(true);
    menu("Profiles", move || {
        vec![
            person("andy", "Andy"),
            person("benoit", "Benoit"),
            person("luis", "Luis"),
            MenuEntry::separator(),
            MenuEntry::item("edit", "Edit...").inset(true),
            MenuEntry::item("add", "Add Profile...").inset(true),
        ]
    })
    .on_activate(move |key: &'static str| {
        if !matches!(key, "edit" | "add") {
            user.set(key);
        }
    })
}

fn themes() -> Menu<&'static str> {
    let theme = signal("system");
    let mode = move |key, label| MenuEntry::radio(key, label, theme.get() == key).keep_open(true);
    menu("Theme", move || {
        vec![
            mode("light", "Light"),
            mode("dark", "Dark"),
            mode("system", "System"),
        ]
    })
    .on_activate(move |key| theme.set(key))
}
// end example

// example: icons
fn icons() -> impl IntoView {
    menubar([
        menu(
            "File",
            vec![
                MenuEntry::item("new", "New File")
                    .with_icon("file")
                    .with_shortcut("⌘N"),
                MenuEntry::item("open", "Open Folder").with_icon("folder"),
                MenuEntry::separator(),
                MenuEntry::item("save", "Save")
                    .with_icon("save")
                    .with_shortcut("⌘S"),
            ],
        ),
        menu(
            "More",
            vec![
                MenuEntry::item("settings", "Settings").with_icon("circle-dashed"),
                MenuEntry::item("help", "Help").with_icon("circle-dashed"),
                MenuEntry::separator(),
                MenuEntry::item("delete", "Delete")
                    .with_icon("circle-dashed")
                    .destructive(true),
            ],
        ),
    ])
    .style(style().width(pct(100)))
}
// end example

// example: shortcuts
fn shortcuts() -> impl IntoView {
    menubar([
        menu(
            "File",
            vec![
                MenuEntry::item("tab", "New Tab").with_shortcut("⌘T"),
                MenuEntry::item("window", "New Window").with_shortcut("⌘N"),
                MenuEntry::item("print", "Print...").with_shortcut("⌘P"),
            ],
        ),
        menu(
            "Edit",
            vec![
                MenuEntry::item("undo", "Undo").with_shortcut("⌘Z"),
                MenuEntry::item("redo", "Redo").with_shortcut("⇧⌘Z"),
                MenuEntry::separator(),
                MenuEntry::item("cut", "Cut").with_shortcut("⌘X"),
                MenuEntry::item("copy", "Copy").with_shortcut("⌘C"),
                MenuEntry::item("paste", "Paste").with_shortcut("⌘V"),
            ],
        ),
    ])
    .style(style().width(pct(100)))
}
// end example

// example: format
fn format_bar() -> impl IntoView {
    let on = signal(vec!["strike", "grid"]);
    let choose = move |key| on.update(|keys| toggle(keys, key));
    let check = move |key, label| {
        MenuEntry::checkbox(key, label, on.with(|keys| keys.contains(&key))).keep_open(true)
    };
    menubar([
        menu("Format", move || {
            vec![
                MenuEntry::item("bold", "Bold")
                    .with_icon("bold")
                    .with_shortcut("⌘B"),
                MenuEntry::item("italic", "Italic")
                    .with_icon("italic")
                    .with_shortcut("⌘I"),
                MenuEntry::item("underline", "Underline")
                    .with_icon("underline")
                    .with_shortcut("⌘U"),
                MenuEntry::separator(),
                check("strike", "Strikethrough"),
                check("code", "Code"),
            ]
        })
        .on_activate(choose),
        menu("View", move || {
            vec![
                check("ruler", "Show Ruler"),
                check("grid", "Show Grid"),
                MenuEntry::separator(),
                MenuEntry::item("zoom-in", "Zoom In").inset(true),
                MenuEntry::item("zoom-out", "Zoom Out").inset(true),
            ]
        })
        .on_activate(choose),
    ])
    .style(style().width(pct(100)))
}
// end example

// example: insert
fn insert() -> impl IntoView {
    menubar([
        menu(
            "Insert",
            vec![
                MenuEntry::submenu(
                    "media",
                    "Media",
                    vec![
                        MenuEntry::item("image", "Image"),
                        MenuEntry::item("video", "Video"),
                        MenuEntry::item("audio", "Audio"),
                    ],
                )
                .with_icon("image"),
                MenuEntry::separator(),
                MenuEntry::item("link", "Link")
                    .with_icon("link")
                    .with_shortcut("⌘K"),
                MenuEntry::item("table", "Table").with_icon("table"),
            ],
        ),
        menu(
            "Tools",
            vec![
                MenuEntry::item("find", "Find & Replace")
                    .with_icon("search")
                    .with_shortcut("⌘F"),
                MenuEntry::item("spell", "Spell Check").with_icon("check"),
            ],
        )
        .width(176),
    ])
    .style(style().width(pct(100)))
}
// end example

// example: destructive
fn destructive() -> impl IntoView {
    menubar([
        menu(
            "File",
            vec![
                MenuEntry::item("new", "New File")
                    .with_icon("file")
                    .with_shortcut("⌘N"),
                MenuEntry::item("open", "Open Folder").with_icon("folder"),
                MenuEntry::separator(),
                MenuEntry::item("delete", "Delete File")
                    .with_icon("trash")
                    .with_shortcut("⌘⌫")
                    .destructive(true),
            ],
        )
        .width(160),
        menu(
            "Account",
            vec![
                MenuEntry::item("profile", "Profile").with_icon("user"),
                MenuEntry::item("settings", "Settings").with_icon("settings"),
                MenuEntry::separator(),
                MenuEntry::item("sign-out", "Sign out")
                    .with_icon("log-out")
                    .destructive(true),
                MenuEntry::separator(),
                MenuEntry::item("delete", "Delete")
                    .with_icon("trash")
                    .destructive(true),
            ],
        ),
    ])
    .style(style().width(pct(100)))
}
// end example

// example: dialog
fn in_dialog() -> impl IntoView {
    let open = signal(false);
    let bar = || {
        menubar([
            menu(
                "File",
                vec![
                    MenuEntry::item("copy", "Copy").with_icon("copy"),
                    MenuEntry::item("cut", "Cut").with_icon("scissors"),
                    MenuEntry::item("paste", "Paste").with_icon("clipboard-paste"),
                    MenuEntry::separator(),
                    MenuEntry::submenu(
                        "more",
                        "More Options",
                        vec![
                            MenuEntry::item("page", "Save Page..."),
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
                ],
            ),
            menu(
                "Edit",
                vec![
                    MenuEntry::item("undo", "Undo").with_shortcut("⌘Z"),
                    MenuEntry::item("redo", "Redo").with_shortcut("⇧⌘Z"),
                ],
            ),
        ])
    };
    dialog("Menubar Example", open)
        .description("Use the menubar below to see the menu options.")
        .content(bar)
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
    menubar([menu("View", entries)
        .width(176)
        .on_activate(move |key: &'static str| {
            shown.update(|shown| match key {
                "bookmarks" | "urls" => toggle(&mut shown.parts, key),
                "light" | "dark" | "system" => shown.theme = key,
                _ => {}
            })
        })])
    .style(style().width(pct(100)))
}
// end example
