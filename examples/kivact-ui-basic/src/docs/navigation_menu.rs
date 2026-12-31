//! Catalog page of Navigation Menu: links to the parts of an app, some in panels.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::style::{Display, Track};
use kivact::ui::{NavigationItem, navigation_menu, navigation_menu_link};

pub(crate) fn page() -> Page {
    Page::new("navigation-menu", "Navigation Menu", "Components", include_str!("navigation_menu.rs"))
        .description("Links to the parts of an app, some of them in panels. navigation_menu takes the entries of the row; at most one panel is open.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::{NavigationItem, navigation_menu, navigation_menu_link};")
        .align(PreviewAlign::Fill)
        .example(Example::new("basic", "Basic", "NavigationItem::panel opens a panel on hover or press, and NavigationItem::link acts at once. Choosing a navigation_menu_link closes its panel.", basic_navigation).wide())
        .example(Example::new("current", "Current page", ".current marks the page the user is on, for the eye and for assistive technology. .disabled turns one entry off, and .indicator(true) draws a mark under the open one.", current_page).wide())
}

// example: basic
fn basic_navigation() -> impl IntoView {
    navigation_menu(
        "Documentation",
        [
            NavigationItem::panel("Getting started", getting_started),
            NavigationItem::panel("Components", components),
            NavigationItem::panel("With Icon", tasks),
            NavigationItem::link("Documentation", || ()),
        ],
    )
}

fn getting_started() -> impl IntoView {
    column((
        navigation_menu_link("Introduction")
            .description("Re-usable components built with Tailwind CSS."),
        navigation_menu_link("Installation")
            .description("How to install dependencies and structure your app."),
        navigation_menu_link("Typography")
            .description("Styles for headings, paragraphs, lists...etc"),
    ))
    .style(style().width(384))
}

fn components() -> impl IntoView {
    let pages = [
        (
            "Alert Dialog",
            "A modal dialog that interrupts the user with important content and expects a response.",
        ),
        (
            "Hover Card",
            "For sighted users to preview content available behind a link.",
        ),
        (
            "Progress",
            "Displays an indicator showing the completion progress of a task, typically displayed as a progress bar.",
        ),
        ("Scroll-area", "Visually or semantically separates content."),
        (
            "Tabs",
            "A set of layered sections of content\u{2014}known as tab panels\u{2014}that are displayed one at a time.",
        ),
        (
            "Tooltip",
            "A popup that displays information related to an element when the element receives keyboard focus or the mouse hovers over it.",
        ),
    ];
    let links = pages.map(|(title, description)| {
        navigation_menu_link(title)
            .description(description)
            .into_view()
    });
    node().child(Vec::from(links)).style(
        style()
            .display(Display::Grid)
            .grid_template_columns((Track::fr(1), Track::fr(1)))
            .gap(8)
            .width(600),
    )
}

fn tasks() -> impl IntoView {
    let links = ["Backlog", "To Do", "Done"].map(|title| {
        navigation_menu_link(title)
            .icon(icon("circle-alert"))
            .into_view()
    });
    column(Vec::from(links)).style(style().width(200))
}
// end example

// example: current
fn current_page() -> impl IntoView {
    let page = signal("Overview");
    let link = move |title: &'static str| {
        navigation_menu_link(title)
            .current(move || page.get() == title)
            .on_press(move || page.set(title))
    };
    navigation_menu(
        "Product",
        [
            NavigationItem::link("Overview", move || page.set("Overview"))
                .current(move || page.get() == "Overview"),
            NavigationItem::panel("Features", move || {
                column((link("Editor"), link("Sync"), link("History"))).style(style().width(200))
            })
            .current(move || page.get() != "Overview"),
            NavigationItem::panel("Enterprise", || text("Coming soon")).disabled(true),
        ],
    )
    .indicator(true)
}
// end example
