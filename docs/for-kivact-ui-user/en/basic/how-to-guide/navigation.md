# Build navigation: sidebar, tabs, breadcrumb, menu bar and pagination

[日本語](../../../jp/basic/how-to-guide/navigation.md)

This guide shows how to let users move around an app: an app shell with a sidebar, tabs inside a page, a breadcrumb trail, a menu bar, a top navigation menu and page numbers. It assumes you have done the [tutorial](../getting-started/README.md).

None of these components keeps the current location. You hold it in a signal (`page`, `current`, ...), pass it to the component and show whatever the signal says. Pressing something writes the signal, and the rest of the screen follows.

## Build an app shell with a sidebar

`kivact::ui::sidebar_provider(open, sidebar, page)` puts a sidebar beside the page area and shares the `open` signal with them. The sidebar is a closure, because a narrow window shows it in a sheet instead. A menu button marks the current page with `.active(..)` and changes it in `.on_press(..)`:

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn shell() -> impl Element {
    let open = signal(true);
    let page = signal("home");
    let entry = move |key: &'static str, label: &'static str, name: &'static str| {
        kivact::ui::sidebar_menu_button(label)
            .icon(icon(name))
            .active(move || page.get() == key)
            .on_press(move || page.set(key))
    };
    let sidebar = move || {
        kivact::ui::sidebar()
            .rail(true)
            .header(basic::large("Acme Inc"))
            .content(
                kivact::ui::sidebar_group("Application").content(kivact::ui::sidebar_menu((
                    entry("home", "Home", "house"),
                    entry("inbox", "Inbox", "inbox"),
                    entry("settings", "Settings", "settings"),
                ))),
            )
    };
    let content = column((
        row((
            kivact::ui::sidebar_trigger(),
            basic::separator()
                .orientation(kivact::view::Orientation::Vertical)
                .style(style().height(16)),
            kivact::ui::breadcrumb(move || vec![
                kivact::interaction::ListItem::new("root", "Acme"),
                kivact::interaction::ListItem::new("current", page.get().to_string()),
            ]),
        ))
        .style(style().height(48).padding_x(12).gap(8).align_items(Align::Center)),
        kivact::ui::heading(move || page.get().to_string(), 4).style(style().padding(12)),
    ))
    .style(style().flex_grow(1));
    column(
        kivact::ui::sidebar_provider(open, sidebar, content)
            .collapsible(kivact::ui::SidebarCollapsible::Icon),
    )
    .style(
        style()
            .size(pct(100), pct(100))
            .background(basic::BACKGROUND)
            .color(basic::FOREGROUND),
    )
}
```

- The provider fills its parent. In a bounded frame, give the parent a width and a height.
- `.collapsible(..)` on the provider decides what closing does: `Offcanvas` (default) slides the sidebar out of view, `Icon` shrinks it to a 48 px column of icons whose labels become tooltips, and `None` cannot be closed. `.rail(true)` adds a thin strip at the edge that toggles it.
- `kivact::ui::sidebar_trigger()`, the rail and Ctrl+B (Cmd+B on macOS) all write `open`. In a window narrower than 768 px they open and close the sheet instead; `.sheet_below(..)` on the provider changes that width, and 0 turns the sheet off. To make the shortcut work anywhere in the window, make the provider the root view of the app.
- `.side(kivact::ui::SidebarSide::Right)` moves the sidebar to the right, and `.variant(kivact::ui::SidebarVariant::Floating)` or `Inset` change how it is framed. `.width(..)` sets the width of the open sidebar, and `.header(..)` on the provider puts a bar over both the sidebar and the page.
- `.header(..)`, `.content(..)` and `.footer(..)` take views. Groups are `kivact::ui::sidebar_group(label)` with `.content(..)` and an optional `.action(..)`; `.open(signal)` lets the label open and close the group. Separate groups with `kivact::ui::sidebar_separator()`.
- A row takes `.badge(..)`, a `.menu(..)` it opens, and an `.action(..)` made by `kivact::ui::sidebar_action(label)`. `.sub(..)` puts a list of `kivact::ui::sidebar_menu_sub_button(label)` under it, and `.open(signal)` lets a press open and close that list.
- Put a search field in the sidebar with `kivact::ui::sidebar_input(signal)`; `.label(..)` names it.
- `kivact::ui::use_sidebar()` gives a view inside the provider the sidebar's `show()`, `hide()` and `toggle()`, and `is_open()`, `is_icon_only()` and `is_sheet()` to read.
- The catalog's Blocks pages show whole pages around a sidebar.

## Switch views with tabs

Tabs are the standard `tabs(label, items, value)`. `current` holds the key of the selected tab, which is always one of the options. `.content(|key| ..)` builds the panel for the selected key:

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn account() -> impl Element {
    let current = signal("account");
    let options = vec![
        ListItem::new("account", "Account"),
        ListItem::new("password", "Password"),
        ListItem::new("billing", "Billing").disabled(true),
    ];
    tabs("Settings", options, current)
        .variant(basic::TabsVariant::Line)
        .content(|key| {
            let (title, body) = match key {
                "account" => ("Account", "Make changes to your account here."),
                _ => ("Password", "Change your password here."),
            };
            column((kivact::ui::heading(title, 4), basic::muted(body))).style(style().gap(8).padding_top(16))
        })
}
```

- The boxed look is the default. `.variant(basic::TabsVariant::Line)` gives the underlined look.
- `.orientation(Orientation::Vertical)` stacks the tabs in a column beside their panel.
- `.end(view)` puts a view, such as a button or a menu, at the end of the row of tabs, and `.stretch(true)` shares the whole width between the tabs.
- The first argument is the accessible name of the tab list. Arrow keys move between tabs.

## Put a link on the page or in a sentence

`kivact::ui::link(label)` is text that opens something. `kivact::ui::link_text(parts)` is a paragraph with links in it: it joins strings, `span(..)`s and `link_span(label, on_press)`s, and the links wrap with the words around them. A link does not navigate by itself; its press handler does:

```rust,no_run
use kivact::prelude::*;
use kivact::ui::{LinkUnderline, link, link_span, link_text};

#[component]
fn sign_up_notes() -> impl Element {
    let page = signal("sign-up");
    column((
        link("Forgot your password?")
            .underline(LinkUnderline::Hover)
            .on_press(move || page.set("reset")),
        link_text((
            "By continuing you agree to our ",
            link_span("Terms of Service", move || page.set("terms")),
            " and ",
            link_span("Privacy Policy", move || page.set("privacy")),
            ".",
        )),
    ))
    .style(style().gap(12).max_width(320))
}
```

- A link takes the font and the color around it. `.underline(..)` is `Always`, `Hover` or `Never`; without it the theme decides (here always).
- `.external(true)` marks a link that leaves the app with an icon, and adds "(opens outside the app)" to its name for assistive technology.
- Tab reaches every link, also those in a paragraph, and Enter activates it. For an action that is not a place to go to, use a `button`, which can look like a link with `.variant(ButtonVariant::Link)`.

## Show where the user is

Pass keyed `ListItem`s to `kivact::ui::breadcrumb(items)`. The last item is the current page; `.on_activate(..)` receives the key of an earlier item:

```rust,no_run
use kivact::prelude::*;

#[component]
fn trail() -> impl Element {
    let at = signal(String::from("Components"));
    kivact::ui::breadcrumb(move || vec![
        kivact::interaction::ListItem::new("home", "Home"),
        kivact::interaction::ListItem::new("components", "Components"),
        kivact::interaction::ListItem::new("current", at.get()),
    ])
    .on_activate(move |key| at.set(if key == "home" { "Home" } else { "Components" }.into()))
}
```

A disabled item is not a link: use `.item(..)` to draw `basic::breadcrumb_ellipsis()` or a menu in place of its label for the levels you leave out. The theme draws a chevron between the items, which follows the reading direction; `.separator(|| view)` replaces it.

## Add a menu bar

`kivact::ui::menubar(menus)` takes a list of standard menus and shows their labels in a row. Each menu keeps its own `.on_activate(..)`, `.placement(..)` and `.width(..)`:

```rust,no_run
use kivact::prelude::*;
use kivact::ui::menubar;
use kivact_ui_basic as basic;

#[component]
fn bar() -> impl Element {
    let last = signal(String::from("Nothing chosen yet."));
    let choose = move |key: &'static str| last.set(format!("Chosen: {key}"));
    column((
        menubar([
            menu(
                "File",
                [
                    MenuEntry::item("new", "New tab").with_shortcut("Ctrl+T"),
                    MenuEntry::separator(),
                    MenuEntry::item("print", "Print...").with_shortcut("Ctrl+P"),
                ],
            )
            .on_activate(choose),
            menu(
                "Edit",
                [
                    MenuEntry::item("undo", "Undo").with_shortcut("Ctrl+Z"),
                    MenuEntry::item("redo", "Redo").with_shortcut("Ctrl+Y"),
                ],
            )
            .on_activate(choose),
        ])
        .style(style().width(240)),
        basic::muted(last),
    ))
    .style(style().gap(12))
}
```

The entries are the same `MenuEntry` values as for any menu (items, check and radio items, headings, submenus; see [Overlays](overlays.md#open-a-menu-from-a-button-or-a-right-click)). Pass a closure as the entries of a menu to make them follow your signals. The bar does not take over the system menu: it is an ordinary row inside your window.

## Link to sections from the top of a page

`navigation_menu(label, items)` is a row of navigation entries. `NavigationItem::link(label, action)` runs `action` when pressed. `NavigationItem::panel(label, content)` opens a panel under the item, and `content` builds that panel's view each time. Use `navigation_menu_link(title)` for the rows inside a panel:

```rust,no_run
use kivact::prelude::*;
use kivact::ui::{NavigationItem, navigation_menu, navigation_menu_link};
use kivact_ui_basic as basic;

#[component]
fn top_nav() -> impl Element {
    let clicks = signal(0usize);
    let getting_started = move || {
        column((
            navigation_menu_link("Introduction")
                .description("How the pieces fit together."),
            navigation_menu_link("Installation")
                .description("Add the crates to your project.")
                .icon(icon("download")),
        ))
        .style(style().width(320))
    };
    column((
        navigation_menu(
            "Navigation",
            [
                NavigationItem::panel("Getting started", getting_started),
                NavigationItem::link("Docs", move || clicks.update(|n| *n += 1)).current(true),
                NavigationItem::link("Community", || ()).disabled(true),
            ],
        )
        .indicator(true),
        basic::muted(move || format!("Docs pressed: {}", clicks.get())),
    ))
    .style(style().gap(12))
}
```

`.current(..)` marks the page the user is on; it works on both kinds of entry and on `navigation_menu_link`. `.disabled(..)` turns one entry off, or the whole row when it is set on the menu. `.indicator(true)` draws a mark under the trigger of the open panel. When the pointer moves from one entry to the next, the new panel slides in from the side it lies on.

## Let the user resize the panes

`kivact::ui::split(sizes, panes)` puts a handle between neighbouring panes. `sizes` is your signal of one share per pane; while it is empty the panes have their default sizes:

```rust,no_run
use kivact::prelude::*;
use kivact::ui::{split, split_pane};

#[component]
fn workspace() -> impl Element {
    let sizes = signal(Vec::new());
    let files = split_pane(text("Files"))
        .default_size(0.25)
        .min_size(0.15)
        .max_size(0.4)
        .collapsible(true);
    split(sizes, (files, text("Editor")))
        .grip(true)
        .style(style().height(240))
}
```

- A pane without limits is the view itself. `split_pane(view)` adds `.min_size(..)`, `.max_size(..)` and `.default_size(..)`, all as shares from 0 to 1. A double click on the handle gives the default sizes back.
- A `.collapsible(true)` pane closes when it is dragged far below its minimum, and Enter on the handle closes and opens it. It closes to `.collapsed_size(..)`, 0 when you leave it out.
- For one pane with a size in pixels beside a flexible one, use `kivact::ui::splitter`. It takes the same `collapsible`, `collapsed_size` and `default_size`, in pixels.

## Page through a long list

`kivact::ui::pagination(count, page)` shows previous and next buttons and the page numbers, with ellipses when there are many. `page` is a zero-based signal and `count` the number of pages:

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn pager() -> impl Element {
    let page = signal(0usize);
    column((
        kivact::ui::pagination(12usize, page),
        basic::muted(move || format!("Page {} of 12", page.get() + 1)),
    ))
    .style(style().gap(12).align_items(Align::Center))
}
```

- `.label_format(|number| format!("p.{number}"))` changes how a page number reads.
- `.arrows(false)` leaves out the previous and next buttons, `.mode(PaginationMode::Arrows)` shows nothing else, and `.has_more(true)` is for a total that is not known yet.
- Use `.item(|cell| ..)` to customize visible cell contents; the page binding still owns selection and navigation.
- The words "Previous", "Next" and the accessible labels come from messages under `pagination.*` that you can replace; see [Theme and tokens](theme-and-tokens.md#choose-the-fonts).
- To page through table rows, `data_table(..).page(page, size)` has pagination built in; see [Data display](data-display.md).

## See also

- [Overlays](overlays.md): menus, popovers and dialogs.
- [Data display](data-display.md): tables with sorting and paging.
- Rustdoc: `cargo doc -p kivact-ui --open` for the sidebar parts and the navigation components.
