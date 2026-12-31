//! Catalog page of Tabs: panels of which one shows at a time.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::TabOverflow;
use kivact::view::{Orientation, OverlayAlign, Placement};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("tabs", "Tabs", "Components", include_str!("tabs.rs"))
        .description("Panels of which one shows at a time. tabs takes the tabs as data and a signal of the shown key; content builds the panel of a key.")
        .usage("use kivact::prelude::*;\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new("basic", "Basic", "The first argument names the tabs for assistive technology.", basic_tabs))
        .example(Example::new("line", "Line", "TabsVariant::Line marks the shown tab with a bar in place of a fill.", line))
        .example(Example::new("variants", "Variants Alignment", "The labels of both variants stand on one line.", variants))
        .example(Example::new("disabled", "Disabled", "A disabled tab cannot be chosen and is skipped by the arrow keys.", disabled))
        .example(Example::new("icons", "With Icons", "with_icon puts an icon before the label.", icons))
        .example(Example::new("icon-only", "Icon Only", "item replaces what a tab shows. The label still names it.", icon_only))
        .example(Example::new("multiple", "Multiple", "The tabs are as wide as their labels; stretch(true) shares the whole width between them.", multiple))
        .example(Example::new("content", "With Content", "content builds the panel of the shown tab, under the tabs.", with_content))
        .example(Example::new("line-content", "Line With Content", "The line variant with panels.", line_with_content))
        .example(Example::new("line-disabled", "Line Disabled", "A disabled tab in the line variant.", line_disabled))
        .example(Example::new("dropdown", "With Dropdown", "end puts a view at the end of the row of tabs.", with_dropdown))
        .example(Example::new("vertical", "Vertical", "Vertical tabs stand in a column beside their panel; the up and down keys move between them.", vertical))
        .example(Example::new("input", "With Input and Button", "end takes several controls as well.", with_input).centered().wide())
        .example(Example::new("overflow", "Overflow", "TabOverflow::Menu moves the tabs that do not fit into a menu; TabOverflow::Scroll scrolls the row.", overflow))
}

// example: basic
fn basic_tabs() -> impl IntoView {
    let shown = signal("home");
    tabs(
        "Account",
        [
            ListItem::new("home", "Home"),
            ListItem::new("settings", "Settings"),
        ],
        shown,
    )
}
// end example

// example: line
fn line() -> impl IntoView {
    let shown = signal("overview");
    tabs(
        "Report",
        [
            ListItem::new("overview", "Overview"),
            ListItem::new("analytics", "Analytics"),
            ListItem::new("reports", "Reports"),
        ],
        shown,
    )
    .variant(basic::TabsVariant::Line)
}
// end example

// example: variants
fn variants() -> impl IntoView {
    let pages = || {
        [
            ListItem::new("overview", "Overview"),
            ListItem::new("analytics", "Analytics"),
        ]
    };
    row((
        tabs("Report", pages(), signal("overview")),
        tabs("Report, underlined", pages(), signal("overview")).variant(basic::TabsVariant::Line),
    ))
    .style(style().gap(16))
}
// end example

// example: disabled
fn disabled() -> impl IntoView {
    let shown = signal("home");
    tabs(
        "Account",
        [
            ListItem::new("home", "Home"),
            ListItem::new("settings", "Disabled").disabled(true),
        ],
        shown,
    )
}
// end example

// example: icons
fn icons() -> impl IntoView {
    let shown = signal("preview");
    tabs(
        "File",
        [
            ListItem::new("preview", "Preview").with_icon("app-window"),
            ListItem::new("code", "Code").with_icon("code"),
        ],
        shown,
    )
}
// end example

// example: icon-only
fn icon_only() -> impl IntoView {
    let shown = signal("home");
    tabs(
        "Pages",
        [
            ListItem::new("home", "Home"),
            ListItem::new("search", "Search"),
            ListItem::new("settings", "Settings"),
        ],
        shown,
    )
    .item(|item, _state| {
        let item = item.get_untracked();
        icon(match *item.key() {
            "home" => "house",
            key => key,
        })
        .name(item.label())
        .style(style().size(16, 16))
    })
}
// end example

// example: multiple
fn multiple() -> impl IntoView {
    let shown = signal("overview");
    tabs(
        "Report",
        [
            ListItem::new("overview", "Overview"),
            ListItem::new("analytics", "Analytics"),
            ListItem::new("reports", "Reports"),
            ListItem::new("settings", "Settings"),
        ],
        shown,
    )
}
// end example

// example: content
fn with_content() -> impl IntoView {
    let shown = signal("account");
    tabs(
        "Settings",
        [
            ListItem::new("account", "Account"),
            ListItem::new("password", "Password"),
            ListItem::new("notifications", "Notifications"),
        ],
        shown,
    )
    .content(|key| {
        panel(match key {
            "account" => "Manage your account preferences and profile information.",
            "password" => "Update your password to keep your account secure.",
            _ => "Configure how you receive notifications and alerts.",
        })
    })
    .style(style().width(pct(100)))
}

/// The bordered box the panels on this page stand in.
fn panel(content: &'static str) -> impl IntoView {
    column(text(content)).style(style().flex_grow(1).border(1, basic::BORDER))
}
// end example

// example: line-content
fn line_with_content() -> impl IntoView {
    let shown = signal("account");
    tabs(
        "Settings",
        [
            ListItem::new("account", "Account"),
            ListItem::new("password", "Password"),
            ListItem::new("notifications", "Notifications"),
        ],
        shown,
    )
    .variant(basic::TabsVariant::Line)
    .content(|key| {
        panel(match key {
            "account" => "Manage your account preferences and profile information.",
            "password" => "Update your password to keep your account secure.",
            _ => "Configure how you receive notifications and alerts.",
        })
    })
    .style(style().width(pct(100)))
}
// end example

// example: line-disabled
fn line_disabled() -> impl IntoView {
    let shown = signal("overview");
    tabs(
        "Report",
        [
            ListItem::new("overview", "Overview"),
            ListItem::new("analytics", "Analytics"),
            ListItem::new("reports", "Reports").disabled(true),
        ],
        shown,
    )
    .variant(basic::TabsVariant::Line)
}
// end example

// example: dropdown
fn with_dropdown() -> impl IntoView {
    let shown = signal("overview");
    let more = menu(
        "More options",
        [
            MenuEntry::item("settings", "Settings"),
            MenuEntry::item("export", "Export"),
            MenuEntry::separator(),
            MenuEntry::item("archive", "Archive"),
        ],
    )
    .placement(Placement::Below.align(OverlayAlign::End))
    .attach(
        button("More options")
            .variant(ButtonVariant::Ghost)
            .hide_label(true)
            .icon(icon("ellipsis")),
    );
    tabs(
        "Report",
        [
            ListItem::new("overview", "Overview"),
            ListItem::new("analytics", "Analytics"),
            ListItem::new("reports", "Reports"),
        ],
        shown,
    )
    .end(more)
    .content(|key| {
        panel(match key {
            "overview" => "View your dashboard metrics and key performance indicators.",
            "analytics" => "Detailed analytics and insights about your data.",
            _ => "Generate and view custom reports.",
        })
    })
    .style(style().width(pct(100)))
}
// end example

// example: vertical
fn vertical() -> impl IntoView {
    let shown = signal("account");
    tabs("Settings", [ListItem::new("account", "Account"), ListItem::new("password", "Password"), ListItem::new("notifications", "Notifications")], shown)
        .orientation(Orientation::Vertical)
        .content(|key| {
            panel(match key {
                "account" => "Manage your account preferences and profile information.",
                "password" => "Update your password to keep your account secure. Use a strong password with a mix of letters, numbers, and symbols.",
                _ => "Configure how you receive notifications and alerts. Choose which types of notifications you want to receive and how you want to receive them.",
            })
        })
    .style(style().width(pct(100)))
}
// end example

// example: input
fn with_input() -> impl IntoView {
    let shown = signal("overview");
    let query = signal(String::new());
    let find = row((
        text_input(query)
            .label("Search")
            .placeholder("Search...")
            .style(style().width(176)),
        button("Action"),
    ))
    .style(style().gap(8).align_items(Align::Center));
    tabs(
        "Report",
        [
            ListItem::new("overview", "Overview"),
            ListItem::new("analytics", "Analytics"),
        ],
        shown,
    )
    .end(find)
    .content(|key| {
        panel(match key {
            "overview" => "View your dashboard metrics and key performance indicators.",
            "analytics" => "Detailed analytics and insights about your data.",
            _ => "Generate and view custom reports.",
        })
    })
    .style(style().max_width(512).width(pct(100)))
}
// end example

// example: overflow
fn overflow() -> impl IntoView {
    let shown = signal(1);
    let files = (1..=12)
        .map(|n| ListItem::new(n, format!("file-{n}.rs")))
        .collect::<Vec<_>>();
    tabs("Open files", files, shown).overflow(TabOverflow::Menu)
}
// end example
