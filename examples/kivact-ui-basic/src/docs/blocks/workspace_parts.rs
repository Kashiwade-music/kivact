//! The rows of the workspace blocks: teams, favorites, workspaces and links.

use kivact::prelude::*;
use kivact::ui::{
    SidebarChevron, SidebarMenuButton, sidebar_action, sidebar_group, sidebar_menu,
    sidebar_menu_button, sidebar_menu_sub_button,
};
use kivact::view::Placement;
use kivact_ui_basic as basic;

/// A page: its emoji and its name. The system's emoji font draws the emoji; the
/// catalog brings none, so these are all characters that font has.
type PageName = (&'static str, &'static str);

const FAVORITES: [PageName; 10] = [
    ("📊", "Project Management & Task Tracking"),
    ("🍳", "Family Recipe Collection & Meal Planning"),
    ("💪", "Fitness Tracker & Workout Routines"),
    ("📚", "Book Notes & Reading List"),
    ("🌱", "Sustainable Gardening Tips & Plant Care"),
    ("🗣️", "Language Learning Progress & Resources"),
    ("🏠", "Home Renovation Ideas & Budget Tracker"),
    ("💰", "Personal Finance & Investment Portfolio"),
    ("🎬", "Movie & TV Show Watchlist with Reviews"),
    ("🏆", "Daily Habit Tracker & Goal Setting"),
];

const WORKSPACES: [(PageName, [PageName; 3]); 5] = [
    (
        ("🏠", "Personal Life Management"),
        [
            ("📔", "Daily Journal & Reflection"),
            ("🍏", "Health & Wellness Tracker"),
            ("🌟", "Personal Growth & Learning Goals"),
        ],
    ),
    (
        ("💼", "Professional Development"),
        [
            ("🎯", "Career Objectives & Milestones"),
            ("🧠", "Skill Acquisition & Training Log"),
            ("🤝", "Networking Contacts & Events"),
        ],
    ),
    (
        ("🎨", "Creative Projects"),
        [
            ("📝", "Writing Ideas & Story Outlines"),
            ("🖼️", "Art & Design Portfolio"),
            ("🎵", "Music Composition & Practice Log"),
        ],
    ),
    (
        ("🏡", "Home Management"),
        [
            ("💰", "Household Budget & Expense Tracking"),
            ("🔧", "Home Maintenance Schedule & Tasks"),
            ("📅", "Family Calendar & Event Planning"),
        ],
    ),
    (
        ("🧳", "Travel & Adventure"),
        [
            ("🗺️", "Trip Planning & Itineraries"),
            ("🌎", "Travel Bucket List & Inspiration"),
            ("📸", "Travel Journal & Photo Gallery"),
        ],
    ),
];

/// The team, with a menu of the others.
pub(crate) fn team_switcher() -> impl IntoView {
    let mark = column(icon("terminal")).style(|| {
        style()
            .size(20, 20)
            .align_items(Align::Center)
            .justify_content(Justify::Center)
            .border_radius(8)
            .background(basic::SIDEBAR_PRIMARY)
            .color(basic::SIDEBAR_PRIMARY_FOREGROUND)
    });
    let teams = vec![
        MenuEntry::heading("Teams"),
        MenuEntry::item("acme", "Acme Inc").with_icon("terminal"),
        MenuEntry::item("corp", "Acme Corp.").with_icon("audio-lines"),
        MenuEntry::item("evil", "Evil Corp.").with_icon("terminal"),
        MenuEntry::separator(),
        MenuEntry::item("add", "Add team").with_icon("plus"),
    ];
    let name = row((
        text("Acme Inc").style(style().font_weight(500)),
        icon("chevron-down").style(style().opacity(0.5)),
    ));
    sidebar_menu(
        sidebar_menu_button("Acme Inc")
            .icon(mark)
            .content(name.style(style().gap(8).align_items(Align::Center)))
            .menu(menu("Teams", teams)),
    )
}

/// The application's places, "Home" on show.
pub(crate) fn places() -> impl IntoView {
    let place = |glyph, name| sidebar_menu_button(name).icon(icon(glyph));
    sidebar_menu((
        place("search", "Search"),
        place("sparkles", "Ask AI"),
        place("house", "Home").active(true),
        place("inbox", "Inbox"),
    ))
}

/// A muted row that would show more of a list.
fn more_row() -> SidebarMenuButton {
    let muted = || style().color(basic::SIDEBAR_FOREGROUND.with_alpha(0.7));
    sidebar_menu_button("More")
        .icon(icon("ellipsis").style(muted()))
        .content(text("More").style(muted()))
}

/// The favorite pages, each with a menu that shows with the pointer.
pub(crate) fn favorites() -> impl IntoView {
    let actions = || {
        menu(
            "More",
            vec![
                MenuEntry::item("remove", "Remove from Favorites").with_icon("star-off"),
                MenuEntry::separator(),
                MenuEntry::item("copy", "Copy Link").with_icon("link"),
                MenuEntry::item("open", "Open in New Tab").with_icon("arrow-up-right"),
                MenuEntry::separator(),
                MenuEntry::item("delete", "Delete").with_icon("trash-2"),
            ],
        )
        .placement(Placement::End)
    };
    let favorite = |(emoji, name): PageName| {
        sidebar_menu_button(name)
            .icon(text(emoji))
            .action(
                sidebar_action("More")
                    .icon(icon("ellipsis"))
                    .menu(actions()),
            )
            .action_on_hover(true)
    };
    let rows = FAVORITES.into_iter().map(favorite).collect::<Vec<_>>();
    sidebar_group("Favorites").content(sidebar_menu((rows, more_row())))
}

/// The workspaces, each with its pages in a list that opens from its emoji.
pub(crate) fn workspaces() -> impl IntoView {
    let workspace = |((emoji, name), pages): (PageName, [PageName; 3])| {
        let links = pages
            .into_iter()
            .map(|(emoji, name)| sidebar_menu_sub_button(name).icon(text(emoji)))
            .collect::<Vec<_>>();
        sidebar_menu_button(name)
            .icon(text(emoji))
            .chevron(SidebarChevron::Icon)
            .open(signal(false))
            .sub(links)
            .action(sidebar_action("Add page").icon(icon("plus")))
            .action_on_hover(true)
    };
    let rows = WORKSPACES.into_iter().map(workspace).collect::<Vec<_>>();
    sidebar_group("Workspaces").content(sidebar_menu((rows, more_row())))
}

/// The links at the end of the sidebar.
pub(crate) fn links() -> impl IntoView {
    let link = |glyph, name| sidebar_menu_button(name).icon(icon(glyph));
    sidebar_group("Links")
        .hide_label(true)
        .style(style().margin_top(kivact::style::auto()))
        .content(sidebar_menu((
            link("calendar", "Calendar"),
            link("settings-2", "Settings"),
            link("blocks", "Templates"),
            link("trash-2", "Trash"),
            link("message-circle-question-mark", "Help"),
        )))
}
