//! The rows the sidebar blocks share: brand, search, navigation, projects and the user.

use super::parts::user_avatar;
use kivact::prelude::*;
use kivact::state::IntoText;
use kivact::ui::{
    SidebarChevron, SidebarMenuButton, sidebar_action, sidebar_group, sidebar_input, sidebar_menu,
    sidebar_menu_button, sidebar_menu_sub_button,
};
use kivact::view::{Node, Placement};
use kivact_ui_basic as basic;

/// A section of the documentation: its title and its pages.
pub(crate) type Section = (&'static str, &'static [&'static str]);

/// The page of the documentation on show.
pub(crate) const CURRENT: &str = "Data Fetching";

/// The documentation the sidebars list.
pub(crate) const DOCS: [Section; 4] = [
    ("Getting Started", &["Installation", "Project Structure"]),
    (
        "Build Your Application",
        &[
            "Routing",
            "Data Fetching",
            "Rendering",
            "Caching",
            "Styling",
            "Optimizing",
            "Configuring",
            "Testing",
            "Authentication",
            "Deploying",
            "Upgrading",
            "Examples",
        ],
    ),
    (
        "API Reference",
        &[
            "Components",
            "File Conventions",
            "Functions",
            "next.config.js Options",
            "CLI",
            "Edge Runtime",
        ],
    ),
    (
        "Architecture",
        &[
            "Accessibility",
            "Fast Refresh",
            "Next.js Compiler",
            "Supported Browsers",
            "Turbopack",
        ],
    ),
];

/// The last section of the longer documentation.
pub(crate) const COMMUNITY: Section = ("Community", &["Contribution Guide"]);

/// An icon on a filled 32 px square: the mark of a product or a team.
pub(crate) fn brand_mark(name: &'static str) -> Node {
    column(icon(name)).style(|| {
        style()
            .size(32, 32)
            .flex_shrink(0)
            .align_items(Align::Center)
            .justify_content(Justify::Center)
            .border_radius(10)
            .background(basic::SIDEBAR_PRIMARY)
            .color(basic::SIDEBAR_PRIMARY_FOREGROUND)
    })
}

/// The documentation's name over its version, as a large row.
pub(crate) fn docs_brand(version: impl IntoText) -> SidebarMenuButton {
    sidebar_menu_button("Documentation")
        .size(ControlSize::Large)
        .icon(brand_mark("gallery-vertical-end"))
        .content(
            column((
                text("Documentation").style(style().font_weight(500)),
                text(version),
            ))
            .style(style().gap(2).line_height(1)),
        )
}

/// The documentation's brand row, with a menu that chooses the version.
pub(crate) fn version_switcher() -> impl IntoView {
    let version = signal("1.0.1");
    let entries = move || {
        ["1.0.1", "1.1.0-alpha", "2.0.0-beta1"]
            .into_iter()
            .map(|each| MenuEntry::radio(each, format!("v{each}"), each == version.get()))
            .collect::<Vec<_>>()
    };
    let versions = menu("Version", entries).on_activate(move |key| version.set(key));
    sidebar_menu(
        docs_brand(move || format!("v{}", version.get()))
            .end(icon("chevrons-up-down"))
            .menu(versions),
    )
}

/// The field that searches the documentation.
pub(crate) fn docs_search() -> impl IntoView {
    sidebar_group("Search")
        .hide_label(true)
        .style(style().padding_y(0))
        .content(
            sidebar_input(signal(String::new()))
                .label("Search")
                .placeholder("Search the docs...")
                .icon(icon("search")),
        )
}

/// One row per page of a section, the current one lit.
pub(crate) fn docs_rows(pages: &'static [&'static str]) -> impl IntoView {
    sidebar_menu(
        pages
            .iter()
            .map(|&page| sidebar_menu_button(page).active(page == CURRENT))
            .collect::<Vec<_>>(),
    )
}

/// One link per page of a section, for the list under a row.
pub(crate) fn docs_links(pages: &'static [&'static str]) -> Vec<View> {
    pages
        .iter()
        .map(|&page| {
            sidebar_menu_sub_button(page)
                .active(page == CURRENT)
                .into_view()
        })
        .collect()
}

/// The documentation as one menu: a row per section over its pages.
pub(crate) fn docs_tree() -> Node {
    let section = |(title, pages): Section| {
        sidebar_menu_button(title)
            .content(text(title).style(style().font_weight(500)))
            .sub(docs_links(pages))
    };
    column(DOCS.into_iter().map(section).collect::<Vec<_>>())
}

/// The application's areas: the icon, the name and the pages of each.
const AREAS: [(&str, &str, &[&str]); 4] = [
    (
        "square-terminal",
        "Playground",
        &["History", "Starred", "Settings"],
    ),
    ("bot", "Models", &["Genesis", "Explorer", "Quantum"]),
    (
        "book-open",
        "Documentation",
        &["Introduction", "Get Started", "Tutorials", "Changelog"],
    ),
    (
        "settings-2",
        "Settings",
        &["General", "Team", "Billing", "Limits"],
    ),
];

/// The application's areas, each with its pages in a list that opens; the
/// first is open.
pub(crate) fn app_areas(chevron: SidebarChevron) -> impl IntoView {
    let area = |(at, (glyph, name, pages)): (
        usize,
        (&'static str, &'static str, &'static [&'static str]),
    )| {
        sidebar_menu_button(name)
            .icon(icon(glyph))
            .chevron(chevron)
            .open(signal(at == 0))
            .sub(docs_links(pages))
    };
    sidebar_group("Platform").content(sidebar_menu(
        AREAS.into_iter().enumerate().map(area).collect::<Vec<_>>(),
    ))
}

/// The projects of the application, each with a menu that shows with the pointer.
pub(crate) fn app_projects() -> impl IntoView {
    let actions = || {
        menu(
            "More",
            vec![
                MenuEntry::item("view", "View Project").with_icon("folder"),
                MenuEntry::item("share", "Share Project").with_icon("share"),
                MenuEntry::separator(),
                MenuEntry::item("delete", "Delete Project").with_icon("trash-2"),
            ],
        )
        .placement(Placement::End)
    };
    let project = |(glyph, name)| {
        sidebar_menu_button(name)
            .icon(icon(glyph))
            .action(
                sidebar_action("More")
                    .icon(icon("ellipsis"))
                    .menu(actions()),
            )
            .action_on_hover(true)
    };
    let projects = [
        ("frame", "Design Engineering"),
        ("chart-pie", "Sales & Marketing"),
        ("map", "Travel"),
    ];
    sidebar_group("Projects").content(sidebar_menu((
        projects.into_iter().map(project).collect::<Vec<_>>(),
        sidebar_menu_button("More").icon(icon("ellipsis")),
    )))
}

/// The links at the foot of the application's sidebar, as small rows.
pub(crate) fn app_help() -> impl IntoView {
    let link = |glyph, name| {
        sidebar_menu_button(name)
            .size(ControlSize::Small)
            .icon(icon(glyph))
    };
    sidebar_group("Help")
        .hide_label(true)
        .style(style().margin_top(kivact::style::auto()))
        .content(sidebar_menu((
            link("life-buoy", "Support"),
            link("send", "Feedback"),
        )))
}

/// A team's name over its plan, as a large row.
pub(crate) fn team_row(glyph: &'static str) -> SidebarMenuButton {
    sidebar_menu_button("Acme Inc")
        .size(ControlSize::Large)
        .icon(brand_mark(glyph))
        .description("Enterprise")
}

/// The signed-in user, with the account's menu.
pub(crate) fn user_menu() -> impl IntoView {
    let account = menu(
        "Account",
        vec![
            MenuEntry::item("upgrade", "Upgrade to Pro").with_icon("sparkles"),
            MenuEntry::separator(),
            MenuEntry::item("account", "Account").with_icon("badge-check"),
            MenuEntry::item("billing", "Billing").with_icon("credit-card"),
            MenuEntry::item("notifications", "Notifications").with_icon("bell"),
            MenuEntry::separator(),
            MenuEntry::item("logout", "Log out").with_icon("log-out"),
        ],
    )
    .placement(Placement::End);
    sidebar_menu(
        sidebar_menu_button("shadcn")
            .size(ControlSize::Large)
            .icon(user_avatar())
            .description("m@example.com")
            .end(icon("chevrons-up-down"))
            .menu(account),
    )
}
