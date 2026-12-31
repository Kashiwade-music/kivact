//! Block sidebar-13: settings in a dialog.

use super::parts::{placeholder, trail};
use kivact::prelude::*;
use kivact::ui::{sidebar, sidebar_group, sidebar_menu, sidebar_menu_button};

// example: sidebar-13
const PAGES: [(&str, &str); 12] = [
    ("bell", "Notifications"),
    ("menu", "Navigation"),
    ("house", "Home"),
    ("paintbrush", "Appearance"),
    ("message-circle", "Messages & media"),
    ("globe", "Language & region"),
    ("keyboard", "Accessibility"),
    ("check", "Mark as read"),
    ("video", "Audio & video"),
    ("link", "Connected accounts"),
    ("lock", "Privacy & visibility"),
    ("settings", "Advanced"),
];

pub(super) fn block() -> impl IntoView {
    let dialog = dialog("Settings", signal(false))
        .hide_title(true)
        .flush(true)
        .style(style().width(800))
        .content(|| {
            row((navigation(), settings_page())).style(style().width(pct(100)).height(500))
        });
    let trigger = button("Open Dialog").size(ControlSize::Small);
    column(dialog.attach(trigger)).style(
        style()
            .width(pct(100))
            .height(pct(100))
            .align_items(Align::Center)
            .justify_content(Justify::Center),
    )
}

/// The settings' pages. Without a provider around it the sidebar stays open.
fn navigation() -> impl IntoView {
    let rows = PAGES
        .into_iter()
        .map(|(glyph, name)| {
            sidebar_menu_button(name)
                .icon(icon(glyph))
                .active(name == "Messages & media")
        })
        .collect::<Vec<_>>();
    sidebar().content(
        sidebar_group("Settings")
            .hide_label(true)
            .content(sidebar_menu(rows)),
    )
}

fn settings_page() -> impl IntoView {
    let options = (0..10)
        .map(|_| placeholder(14.0).style(style().aspect_ratio(16.0 / 9.0).max_width(768)))
        .collect::<Vec<_>>();
    column((
        row(trail(&["Settings"], "Messages & media")).style(
            style()
                .height(64)
                .flex_shrink(0)
                .align_items(Align::Center)
                .padding_x(16),
        ),
        scroll(grid(options).style(style().gap(16).padding(16).padding_top(0)))
            .style(style().flex_grow(1).min_height(0)),
    ))
    .style(style().flex_grow(1).flex_basis(0).min_width(0).height(480))
}
// end example
