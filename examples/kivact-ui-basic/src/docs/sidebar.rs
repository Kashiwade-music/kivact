//! Catalog page of Sidebar: the official examples, then each part and option on its own.

use super::blocks::parts::{header_bar, placeholder_page, user_avatar};
use super::blocks::sidebar_parts::{DOCS, docs_links, docs_rows, docs_search};
use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::{
    SidebarChevron, SidebarCollapsible, SidebarMenuButtonVariant, SidebarResize, SidebarSide,
    SidebarVariant, item_row, sidebar, sidebar_action, sidebar_group, sidebar_input, sidebar_menu,
    sidebar_menu_button, sidebar_menu_skeleton, sidebar_menu_sub_button, sidebar_provider,
    sidebar_separator, sidebar_trigger,
};
use kivact::view::{Asset, Placement};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("sidebar", "Sidebar", "Components", include_str!("sidebar.rs"))
        .description("Navigation beside the page. sidebar_provider(open, sidebar, page) lays them out and shares the open state; the trigger, the rail and Ctrl+B (Cmd+B on a Mac) change it. In a window narrower than 768 px the sidebar is a sheet over the page.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::{sidebar, sidebar_group, sidebar_menu, sidebar_menu_button, sidebar_provider};")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "sidebar",
            "Sidebar",
            "The header holds a row that opens a menu and a search field; every section of the documentation is a group.",
            docs_sidebar,
        ).bleed())
        .example(Example::new(
            "floating",
            "Floating",
            "SidebarVariant::Floating draws the sidebar as a card inside the edges. Each row opens a menu at its side.",
            floating,
        ).bleed())
        .example(Example::new(
            "icon",
            "Icon",
            "SidebarCollapsible::Icon closes the sidebar to a column of icons, and their labels show as tooltips. A row with sub_open opens the list under it.",
            icon_sidebar,
        ).bleed())
        .example(Example::new(
            "inset",
            "Inset",
            "SidebarVariant::Inset draws the page as a card. SidebarChevron::Action makes the chevron a button of its own, beside the row's.",
            inset,
        ).bleed())
        .example(Example::new(
            "rows",
            "Rows",
            "A row has three sizes and an outlined variant, and can carry a badge, a description, an action, a menu or a list under it. Without a provider, sidebar is a plain column that stays open.",
            rows,
        ).wide())
        .example(Example::new(
            "groups",
            "Groups",
            "A group can hold an action beside its label, or open and close with it. sidebar_menu_skeleton stands in for rows that load.",
            groups,
        ).wide())
        .example(Example::new(
            "right",
            "Right side, resizable",
            "SidebarSide::Right puts the sidebar after the page. resize lets the user drag its edge, or move it with the arrow keys.",
            right,
        ).wide())
        .example(Example::new(
            "sheet",
            "Sheet in a narrow window",
            "Below the width sheet_below gives, the sidebar is a sheet that the trigger opens. This one is always a sheet.",
            sheet,
        ).wide())
}

// example: sidebar
fn docs_sidebar() -> impl IntoView {
    let version = signal("1.0.1");
    let entries = move || {
        ["1.0.1", "1.1.0-alpha", "2.0.0-beta1"]
            .into_iter()
            .map(|each| MenuEntry::radio(each, format!("v{each}"), each == version.get()))
            .collect::<Vec<_>>()
    };
    let name = |version| {
        item_row("Documentation")
            .title_content(
                text("Documentation").style(style().font_size(14).line_height(20.0 / 14.0)),
            )
            .description(version)
            .style(style().padding(0))
    };
    let brand = move || {
        sidebar_menu_button("Documentation")
            .size(ControlSize::Large)
            .content(name(move || format!("v{}", version.get())))
            .end(icon("chevrons-up-down"))
            .menu(menu("Version", entries).on_activate(move |key| version.set(key)))
    };
    let navigation = move || {
        let sections = DOCS
            .into_iter()
            .map(|(title, pages)| sidebar_group(title).content(docs_rows(pages)))
            .collect::<Vec<_>>();
        sidebar()
            .rail(true)
            .header((sidebar_menu(brand()), docs_search()))
            .content(sections)
    };
    let page = column((
        header_bar(sidebar_trigger().style(style().margin_left(-4))),
        placeholder_page(),
    ));
    sidebar_provider(signal(true), navigation, page.style(style().flex_grow(1)))
}
// end example

// example: floating
fn floating() -> impl IntoView {
    fn section((title, pages): (&'static str, &'static [&'static str])) -> impl IntoView {
        let entries = pages
            .iter()
            .map(|&page| MenuEntry::item(page, page))
            .collect::<Vec<_>>();
        sidebar_menu_button(title)
            .end(icon("ellipsis"))
            .menu(menu(title, entries).placement(Placement::End))
    }
    fn newsletter() -> impl IntoView {
        kivact::ui::card(
            column((
                sidebar_input(signal(String::new()))
                    .label("Email")
                    .placeholder("Email"),
                button("Subscribe").size(ControlSize::Small).style(
                    style()
                        .background(basic::SIDEBAR_PRIMARY)
                        .color(basic::SIDEBAR_PRIMARY_FOREGROUND),
                ),
            ))
            .style(style().gap(8)),
        )
        .variant(basic::CardSize::Sm)
        .header(
            basic::card_header("Subscribe to our newsletter")
                .description("Opt-in to receive updates and news about the sidebar."),
        )
    }
    let navigation = || {
        let sections = DOCS.into_iter().map(section).collect::<Vec<_>>();
        sidebar()
            .rail(true)
            .header(sidebar_menu(
                sidebar_menu_button("Documentation")
                    .size(ControlSize::Large)
                    .content(
                        item_row("Documentation")
                            .title_content(
                                text("Documentation")
                                    .style(style().font_size(14).line_height(20.0 / 14.0)),
                            )
                            .description("v1.0.0")
                            .style(style().padding(0)),
                    ),
            ))
            .content(
                sidebar_group("Documentation")
                    .hide_label(true)
                    .content(sidebar_menu(sections)),
            )
            .footer(
                sidebar_group("Newsletter")
                    .hide_label(true)
                    .style(style().padding_x(0))
                    .content(newsletter()),
            )
    };
    let page = column((
        header_bar(sidebar_trigger().style(style().margin_left(-4)))
            .style(style().border_bottom(1, basic::BORDER)),
        placeholder_page(),
    ));
    sidebar_provider(signal(true), navigation, page.style(style().flex_grow(1)))
        .variant(SidebarVariant::Floating)
}
// end example

// example: icon
fn area(
    glyph: &'static str,
    name: &'static str,
    pages: &'static [&'static str],
    open: bool,
) -> impl IntoView {
    sidebar_menu_button(name)
        .icon(icon(glyph))
        .open(signal(open))
        .sub(docs_links(pages))
}

/// The team's own mark: a picture in the colors of the primary button.
fn team_mark() -> impl IntoView {
    const STROKES: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="none" stroke="currentColor" stroke-linecap="round" stroke-width="32"><path d="M208 128 128 208M192 40 40 192"/></svg>"#;
    column(icon(Asset::from(STROKES))).style(
        style()
            .size(32, 32)
            .align_items(Align::Center)
            .justify_content(Justify::Center)
            .background(basic::PRIMARY)
            .color(basic::PRIMARY_FOREGROUND),
    )
}

fn team_row() -> impl IntoView {
    let teams = ["Acme Inc", "Acme Corp.", "Evil Corp."].map(|team| MenuEntry::item(team, team));
    sidebar_menu_button("Acme Inc")
        .size(ControlSize::Large)
        .icon(team_mark())
        .description("Enterprise")
        .end(icon("chevrons-up-down"))
        .menu(menu(
            "Teams",
            vec![MenuEntry::group("Teams", teams.to_vec())],
        ))
}

fn user_row() -> impl IntoView {
    let entries =
        ["Account", "Billing", "Settings", "Log out"].map(|name| MenuEntry::item(name, name));
    sidebar_menu_button("shadcn")
        .size(ControlSize::Large)
        .icon(user_avatar())
        .description("m@example.com")
        .end(icon("chevrons-up-down"))
        .menu(menu("Account", entries.to_vec()))
}

fn icon_sidebar() -> impl IntoView {
    let navigation = || {
        let platform = sidebar_menu((
            area(
                "square-terminal",
                "Playground",
                &["History", "Starred", "Settings"],
                true,
            ),
            area("bot", "Models", &["Genesis", "Explorer", "Quantum"], false),
            area(
                "book-open",
                "Documentation",
                &["Introduction", "Get Started", "Tutorials", "Changelog"],
                false,
            ),
            area(
                "settings-2",
                "Settings",
                &["General", "Team", "Billing", "Limits"],
                false,
            ),
        ));
        let projects = sidebar_menu((
            sidebar_menu_button("Design Engineering").icon(icon("frame")),
            sidebar_menu_button("Sales & Marketing").icon(icon("chart-pie")),
            sidebar_menu_button("Travel").icon(icon("map")),
        ));
        sidebar()
            .rail(true)
            .header(sidebar_menu(team_row()))
            .content((
                sidebar_group("Platform").content(platform),
                sidebar_group("Projects").content(projects),
            ))
            .footer(sidebar_menu(user_row()))
    };
    let page = column((
        header_bar(sidebar_trigger().style(style().margin_left(-4)))
            .style(style().border_bottom(1, basic::BORDER)),
        placeholder_page().style(style().padding_top(0)),
    ));
    sidebar_provider(signal(true), navigation, page.style(style().flex_grow(1)))
        .collapsible(SidebarCollapsible::Icon)
}
// end example

// example: inset
fn inset() -> impl IntoView {
    fn area(
        glyph: &'static str,
        name: &'static str,
        pages: &'static [&'static str],
    ) -> impl IntoView {
        let links = pages
            .iter()
            .map(|&page| sidebar_menu_sub_button(page))
            .collect::<Vec<_>>();
        sidebar_menu_button(name)
            .icon(icon(glyph))
            .active(name == "Dashboard")
            .chevron(SidebarChevron::Action)
            .open(signal(name == "Dashboard"))
            .sub(links)
    }
    fn link(glyph: &'static str, name: &'static str) -> kivact::ui::SidebarMenuButton {
        sidebar_menu_button(name).icon(icon(glyph))
    }
    let navigation = || {
        let shop = sidebar_menu((
            area("house", "Dashboard", &["Overview", "Analytics"]),
            area("chart-line", "Analytics", &["Reports", "Metrics"]),
            area(
                "shopping-bag",
                "Orders",
                &["All Orders", "Pending", "Completed"],
            ),
            area("shopping-cart", "Products", &["All Products", "Categories"]),
            link("file", "Invoices"),
            link("user", "Customers"),
            link("settings-2", "Settings"),
        ));
        let help = sidebar_menu((
            link("life-buoy", "Support").size(ControlSize::Small),
            link("send", "Feedback").size(ControlSize::Small),
        ));
        sidebar().rail(true).content((
            sidebar_group("Dashboard").content(shop),
            sidebar_group("Help")
                .hide_label(true)
                .style(style().margin_top(kivact::style::auto()))
                .content(help),
        ))
    };
    let page = column((
        header_bar(sidebar_trigger().style(style().margin_left(-4)))
            .style(style().border_bottom(1, basic::BORDER)),
        placeholder_page(),
    ));
    sidebar_provider(signal(true), navigation, page.style(style().flex_grow(1)))
        .variant(SidebarVariant::Inset)
}
// end example

// example: rows
/// Rows with lists: the chevron stands at the end, at the start, on its own or over the icon.
fn chevrons() -> impl IntoView {
    sidebar_menu((
        sidebar_menu_button("Chevron at the end")
            .icon(icon("folder"))
            .open(signal(true))
            .sub((
                sidebar_menu_sub_button("Current page").active(true),
                sidebar_menu_sub_button("Other page"),
            )),
        sidebar_menu_button("Chevron at the start")
            .icon(icon("folder"))
            .chevron(SidebarChevron::Start)
            .open(signal(false))
            .sub(sidebar_menu_sub_button("Page")),
        sidebar_menu_button("Chevron of its own")
            .icon(icon("folder"))
            .chevron(SidebarChevron::Action)
            .open(signal(false))
            .sub(sidebar_menu_sub_button("Page")),
        sidebar_menu_button("Chevron over the icon")
            .icon(icon("folder"))
            .chevron(SidebarChevron::Icon)
            .open(signal(false))
            .sub(sidebar_menu_sub_button("Page")),
    ))
}

fn rows() -> impl IntoView {
    let sizes = sidebar_menu((
        sidebar_menu_button("Small")
            .size(ControlSize::Small)
            .icon(icon("house")),
        sidebar_menu_button("Default").icon(icon("inbox")),
        sidebar_menu_button("Large")
            .size(ControlSize::Large)
            .icon(icon("settings")),
    ));
    let outlined = sidebar_menu((
        sidebar_menu_button("Outlined")
            .icon(icon("calendar"))
            .variant(SidebarMenuButtonVariant::Outline),
        sidebar_menu_button("Outlined, active")
            .icon(icon("search"))
            .active(true)
            .variant(SidebarMenuButtonVariant::Outline),
    ))
    .style(style().gap(8));
    let more = || {
        menu(
            "More",
            vec![
                MenuEntry::item("rename", "Rename"),
                MenuEntry::item("delete", "Delete"),
            ],
        )
    };
    let parts = sidebar_menu((
        sidebar_menu_button("Active")
            .icon(icon("house"))
            .active(true),
        sidebar_menu_button("Badge").icon(icon("inbox")).badge("24"),
        sidebar_menu_button("Disabled")
            .icon(icon("lock"))
            .disabled(true),
        sidebar_menu_button("Action")
            .icon(icon("folder"))
            .action(sidebar_action("More").icon(icon("ellipsis")).menu(more())),
        sidebar_menu_button("Action on hover")
            .icon(icon("folder"))
            .action(sidebar_action("Add").icon(icon("plus")))
            .action_on_hover(true),
        sidebar_menu_button("Menu")
            .icon(icon("user"))
            .end(icon("chevrons-up-down"))
            .menu(more()),
    ));
    row((
        sidebar().content((
            sidebar_group("Sizes").content(sizes),
            sidebar_group("Outline").content(outlined),
        )),
        sidebar().content(sidebar_group("Parts").content(parts)),
        sidebar().content(sidebar_group("Lists").content(chevrons())),
    ))
    .style(style().gap(16).align_items(Align::Start))
}
// end example

// example: groups
fn groups() -> impl IntoView {
    let row_of =
        |glyph: &'static str, name: &'static str| sidebar_menu_button(name).icon(icon(glyph));
    let search = signal(String::new());
    let projects = sidebar_group("Projects")
        .action(sidebar_action("Add project").icon(icon("plus")))
        .content(sidebar_menu((
            row_of("frame", "Design"),
            row_of("map", "Travel"),
        )));
    let help = sidebar_group("Help")
        .open(signal(true))
        .content(sidebar_menu((
            row_of("life-buoy", "Support"),
            row_of("send", "Feedback"),
        )));
    let loading = sidebar_group("Loading").content(sidebar_menu((
        sidebar_menu_skeleton().show_icon(true),
        sidebar_menu_skeleton().show_icon(true),
        sidebar_menu_skeleton(),
    )));
    row((
        sidebar()
            .header(
                sidebar_input(search)
                    .label("Search")
                    .placeholder("Search...")
                    .icon(icon("search")),
            )
            .content((projects, sidebar_separator(), help)),
        sidebar().content((
            sidebar_group("Team")
                .description("People who can edit")
                .content(sidebar_menu((
                    row_of("user", "Ada"),
                    row_of("user", "Grace"),
                ))),
            loading,
        )),
    ))
    .style(style().gap(16).align_items(Align::Start))
}
// end example

// example: right
fn right() -> impl IntoView {
    let width = signal(220.0);
    let navigation = || {
        sidebar().content(sidebar_group("On this page").content(sidebar_menu((
            sidebar_menu_button("Overview").active(true),
            sidebar_menu_button("Install"),
            sidebar_menu_button("Use"),
        ))))
    };
    let page = column((
        header_bar(sidebar_trigger()),
        text(move || format!("The sidebar is {:.0} px wide.", width.get()))
            .style(style().padding(16)),
    ));
    column(
        sidebar_provider(signal(true), navigation, page)
            .side(SidebarSide::Right)
            .resize(SidebarResize {
                width,
                min: 160.0,
                max: 320.0,
            })
            .sheet_below(0.0),
    )
    .style(style().width(pct(100)).height(280).border(1, basic::BORDER))
}
// end example

// example: sheet
fn sheet() -> impl IntoView {
    let navigation = || {
        sidebar()
            .header(sidebar_menu(
                sidebar_menu_button("Acme Inc").icon(icon("command")),
            ))
            .content(sidebar_group("Application").content(sidebar_menu((
                sidebar_menu_button("Home").icon(icon("house")).active(true),
                sidebar_menu_button("Inbox").icon(icon("inbox")).badge("3"),
            ))))
    };
    let page = column((
        header_bar(sidebar_trigger()),
        text("Press the button to open the sidebar over the page.").style(style().padding(16)),
    ));
    column(sidebar_provider(signal(true), navigation, page).sheet_below(f64::INFINITY))
        .style(style().width(pct(100)).height(200).border(1, basic::BORDER))
}
// end example
