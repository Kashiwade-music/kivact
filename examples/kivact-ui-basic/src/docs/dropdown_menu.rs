//! Catalog page of Dropdown Menu: a button that opens a list of actions.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::avatar;
use kivact::view::{Asset, OverlayAlign, Placement};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    let page = Page::new("dropdown-menu", "Dropdown Menu", "Components", include_str!("dropdown_menu.rs"))
        .description("A button that opens a list of actions. The rows are data (MenuEntry); on_activate gets the key of the chosen one.")
        .usage("use kivact::prelude::*;")
        .align(PreviewAlign::Fill)
        .example(
            Example::new(
                "basic",
                "Basic",
                "menu draws an outline button and opens the rows under it. A separator is a rule, a heading names the rows after it, and a disabled row takes no input.",
                basic_menu,
            ),
        )
        .example(
            Example::new(
                "complex",
                "Complex",
                "Icons, shortcuts, check marks and a submenu in one menu. width fixes the width of the menu.",
                complex,
            ),
        )
        .example(
            Example::new(
                "sides",
                "Sides",
                "placement is the side of the button the menu opens on. Start and End follow the reading direction.",
                sides,
            ).wide(),
        )
        .example(
            Example::new(
                "icons",
                "With Icons",
                "with_icon puts an icon before the label; destructive colors a row that deletes or ends something.",
                icons,
            ),
        )
        .example(
            Example::new(
                "shortcuts",
                "With Shortcuts",
                "with_shortcut shows a key combination at the end of a row. It only shows it: bind the keys in the app.",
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
        )
        .example(
            Example::new(
                "checkboxes",
                "With Checkboxes",
                "A checkbox entry shows a state of yours; on_activate changes it. keep_open leaves the menu open after a choice.",
                checkboxes,
            ),
        );
    more(page)
}

/// The second half of the examples.
fn more(page: Page) -> Page {
    page.example(Example::new(
        "checkboxes-icons",
        "Checkboxes with Icons",
        "A check row can have an icon as well.",
        checkboxes_icons,
    ))
    .example(Example::new(
        "radio",
        "With Radio Group",
        "Radio entries show one choice of several.",
        radio,
    ))
    .example(Example::new(
        "radio-icons",
        "Radio with Icons",
        "A radio row can have an icon as well.",
        radio_icons,
    ))
    .example(Example::new(
        "destructive",
        "With Destructive Items",
        "destructive(true) marks the row in the destructive color.",
        destructive,
    ))
    .example(Example::new(
        "avatar",
        "With Avatar",
        "attach opens the menu from a trigger of your own: any button, with any content.",
        with_avatar,
    ))
    .example(Example::new(
        "dialog",
        "In Dialog",
        "A menu works in a dialog; Escape closes the menu first.",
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
fn basic_menu() -> impl IntoView {
    menu(
        "Open",
        vec![
            MenuEntry::heading("My Account"),
            MenuEntry::item("profile", "Profile"),
            MenuEntry::item("billing", "Billing"),
            MenuEntry::item("settings", "Settings"),
            MenuEntry::separator(),
            MenuEntry::item("github", "GitHub"),
            MenuEntry::item("support", "Support"),
            MenuEntry::item("api", "API").disabled(true),
        ],
    )
    .on_activate(|_: &'static str| ())
}
// end example

// example: complex
fn complex() -> impl IntoView {
    let shown = signal(vec!["sidebar"]);
    let entries = move || {
        let check = |key, label| {
            MenuEntry::checkbox(key, label, shown.with(|keys| keys.contains(&key))).keep_open(true)
        };
        vec![
            MenuEntry::heading("My Account"),
            MenuEntry::item("profile", "Profile")
                .with_icon("user")
                .with_shortcut("⇧⌘P"),
            MenuEntry::item("billing", "Billing")
                .with_icon("credit-card")
                .with_shortcut("⌘B"),
            MenuEntry::item("settings", "Settings")
                .with_icon("settings")
                .with_shortcut("⌘S"),
            MenuEntry::separator(),
            MenuEntry::heading("View"),
            check("sidebar", "Sidebar").with_icon("panel-left"),
            check("status", "Status Bar").with_icon("panels-top-left"),
            MenuEntry::separator(),
            MenuEntry::submenu(
                "invite",
                "Invite Users",
                vec![
                    MenuEntry::item("email", "Email").with_icon("mail"),
                    MenuEntry::item("message", "Message").with_icon("message-square"),
                    MenuEntry::separator(),
                    MenuEntry::item("more", "More...").with_icon("circle-plus"),
                ],
            )
            .with_icon("users"),
            MenuEntry::separator(),
            MenuEntry::item("support", "Support").with_icon("circle-help"),
            MenuEntry::item("sign-out", "Sign Out")
                .with_icon("log-out")
                .with_shortcut("⇧⌘Q")
                .destructive(true),
        ]
    };
    menu("Complex Menu", entries)
        .width(224)
        .on_activate(move |key: &'static str| {
            if matches!(key, "sidebar" | "status") {
                shown.update(|keys| toggle(keys, key));
            }
        })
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
    let menus = sides.map(|(label, side)| {
        menu(
            label,
            vec![
                MenuEntry::item("profile", "Profile"),
                MenuEntry::item("billing", "Billing"),
                MenuEntry::item("settings", "Settings"),
            ],
        )
        .placement(side)
        .into_view()
    });
    row(Vec::from(menus)).style(
        style()
            .width(pct(100))
            .flex_wrap(true)
            .justify_content(Justify::Center)
            .gap(8),
    )
}
// end example

// example: icons
fn icons() -> impl IntoView {
    menu(
        "Open",
        vec![
            MenuEntry::item("profile", "Profile").with_icon("user"),
            MenuEntry::item("billing", "Billing").with_icon("credit-card"),
            MenuEntry::item("settings", "Settings").with_icon("settings"),
            MenuEntry::separator(),
            MenuEntry::item("log-out", "Log out")
                .with_icon("log-out")
                .destructive(true),
        ],
    )
}
// end example

// example: shortcuts
fn shortcuts() -> impl IntoView {
    menu(
        "Open",
        vec![
            MenuEntry::heading("My Account"),
            MenuEntry::item("profile", "Profile").with_shortcut("⇧⌘P"),
            MenuEntry::item("billing", "Billing").with_shortcut("⌘B"),
            MenuEntry::item("settings", "Settings").with_shortcut("⌘S"),
            MenuEntry::item("keyboard", "Keyboard shortcuts").with_shortcut("⌘K"),
            MenuEntry::separator(),
            MenuEntry::item("log-out", "Log out").with_shortcut("⇧⌘Q"),
        ],
    )
}
// end example

// example: submenu
fn submenu() -> impl IntoView {
    menu(
        "Open",
        vec![
            MenuEntry::item("team", "Team"),
            MenuEntry::submenu(
                "invite",
                "Invite users",
                vec![
                    MenuEntry::item("email", "Email"),
                    MenuEntry::item("message", "Message"),
                    MenuEntry::separator(),
                    MenuEntry::item("more", "More..."),
                ],
            ),
            MenuEntry::item("new-team", "New Team").with_shortcut("⌘+T"),
        ],
    )
}
// end example

// example: checkboxes
fn checkboxes() -> impl IntoView {
    let shown = signal(vec!["status"]);
    let entries = move || {
        let check = |key, label| {
            MenuEntry::checkbox(key, label, shown.with(|keys| keys.contains(&key))).keep_open(true)
        };
        vec![
            MenuEntry::heading("Appearance"),
            check("status", "Status Bar").with_icon("panels-top-left"),
            check("activity", "Activity Bar")
                .with_icon("activity")
                .disabled(true),
            check("panel", "Panel").with_icon("panel-left"),
        ]
    };
    menu("Checkboxes", entries)
        .width(160)
        .on_activate(move |key| shown.update(|keys| toggle(keys, key)))
}
// end example

// example: checkboxes-icons
fn checkboxes_icons() -> impl IntoView {
    let wanted = signal(vec!["email", "push"]);
    let entries = move || {
        let check = |key, label| {
            MenuEntry::checkbox(key, label, wanted.with(|keys| keys.contains(&key))).keep_open(true)
        };
        vec![
            MenuEntry::heading("Notification Preferences"),
            check("email", "Email notifications").with_icon("mail"),
            check("sms", "SMS notifications").with_icon("message-square"),
            check("push", "Push notifications").with_icon("bell"),
        ]
    };
    menu("Notifications", entries)
        .width(224)
        .on_activate(move |key| wanted.update(|keys| toggle(keys, key)))
}
// end example

// example: radio
fn radio() -> impl IntoView {
    let position = signal("bottom");
    let entries = move || {
        let side = |key, label| MenuEntry::radio(key, label, position.get() == key).keep_open(true);
        vec![
            MenuEntry::heading("Panel Position"),
            side("top", "Top").with_icon("arrow-up"),
            side("bottom", "Bottom").with_icon("arrow-down"),
            side("right", "Right")
                .with_icon("arrow-right")
                .disabled(true),
        ]
    };
    menu("Radio Group", entries).on_activate(move |key| position.set(key))
}
// end example

// example: radio-icons
fn radio_icons() -> impl IntoView {
    let method = signal("card");
    let entries = move || {
        let pay = |key, label| MenuEntry::radio(key, label, method.get() == key).keep_open(true);
        vec![
            MenuEntry::heading("Select Payment Method"),
            pay("card", "Credit Card").with_icon("credit-card"),
            pay("paypal", "PayPal").with_icon("wallet"),
            pay("bank", "Bank Transfer").with_icon("building-2"),
        ]
    };
    menu("Payment Method", entries)
        .width(224)
        .on_activate(move |key| method.set(key))
}
// end example

// example: destructive
fn destructive() -> impl IntoView {
    menu(
        "Actions",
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
}
// end example

// example: avatar
fn with_avatar() -> impl IntoView {
    let photo: &'static [u8] = include_bytes!("../../assets/images/avatar.png");
    let photo = || Some(Asset::from(photo));
    let entries = || {
        vec![
            MenuEntry::item("account", "Account").with_icon("badge-check"),
            MenuEntry::item("billing", "Billing").with_icon("credit-card"),
            MenuEntry::item("notifications", "Notifications").with_icon("bell"),
            MenuEntry::separator(),
            MenuEntry::item("sign-out", "Sign Out").with_icon("log-out"),
        ]
    };
    let person = column((
        text("shadcn").style(style().font_size(14).line_height(1.25).font_weight(600)),
        text("shadcn@example.com").style(style().color(basic::MUTED_FOREGROUND)),
    ))
    .style(style().flex_grow(1));
    let chevrons =
        icon("chevrons-up-down").style(style().size(16, 16).color(basic::MUTED_FOREGROUND));
    row((
        menu("Account", entries()).width(224).attach(
            button("shadcn")
                .variant(ButtonVariant::Outline)
                .hide_label(true)
                .children((avatar("CN").src(photo()), person, chevrons))
                .style(style().height(48).width(200).padding_x(8)),
        ),
        menu("Account", entries())
            .placement(Placement::Above.align(OverlayAlign::End))
            .attach(
                button("shadcn")
                    .variant(ButtonVariant::Ghost)
                    .hide_label(true)
                    .children(avatar("LR").src(photo()))
                    .style(style().size(32, 32).padding(0)),
            ),
    ))
    .style(
        style()
            .width(pct(100))
            .gap(16)
            .align_items(Align::Center)
            .justify_content(Justify::SpaceBetween),
    )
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
    dialog("Dropdown Menu Example", open)
        .description("Click the button below to see the dropdown menu.")
        .content(move || menu("Open Menu", entries()).style(style().align_self(Align::Start)))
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
    menu("Open", entries)
        .width(176)
        .on_activate(move |key: &'static str| {
            shown.update(|shown| match key {
                "bookmarks" | "urls" => toggle(&mut shown.parts, key),
                "light" | "dark" | "system" => shown.theme = key,
                _ => {}
            })
        })
}
// end example
