//! Block sidebar-10: a workspace, with the page's actions in a popover.

use super::parts::{divider, placeholder, trail};
use super::workspace_parts::{favorites, links, places, team_switcher, workspaces};
use kivact::prelude::*;
use kivact::ui::{
    DialogKind, sidebar, sidebar_group, sidebar_menu, sidebar_menu_button, sidebar_provider,
    sidebar_trigger,
};
use kivact::view::{OverlayAlign, Placement};
use kivact_ui_basic as basic;

// example: sidebar-10
const ACTIONS: [&[(&str, &str)]; 4] = [
    &[
        ("settings-2", "Customize Page"),
        ("file-text", "Turn into wiki"),
    ],
    &[
        ("link", "Copy Link"),
        ("copy", "Duplicate"),
        ("corner-up-right", "Move to"),
        ("trash-2", "Move to Trash"),
    ],
    &[
        ("corner-up-left", "Undo"),
        ("chart-line", "View analytics"),
        ("gallery-vertical-end", "Version History"),
        ("trash", "Show delete pages"),
        ("bell", "Notifications"),
    ],
    &[("arrow-up", "Import"), ("arrow-down", "Export")],
];

pub(super) fn block() -> impl IntoView {
    let wide = |height: f64| {
        placeholder(14.0).style(style().height(height).width(pct(100)).max_width(768))
    };
    let content = column((
        wide(96.0),
        wide(0.0).style(style().height(kivact::style::auto()).flex_grow(1)),
    ));
    let page = column((
        header(),
        content.style(
            style()
                .flex_grow(1)
                .align_items(Align::Center)
                .gap(16)
                .padding_x(16)
                .padding_y(40),
        ),
    ));
    sidebar_provider(signal(true), navigation, page.style(style().flex_grow(1)))
}

fn navigation() -> impl IntoView {
    sidebar()
        .rail(true)
        .bordered(false)
        .header((team_switcher(), places()))
        .content((favorites(), workspaces(), links()))
}

fn header() -> impl IntoView {
    let title = trail(&[], "Project Management & Task Tracking");
    row((
        sidebar_trigger(),
        divider(),
        row(title).style(style().margin_left(8).flex_grow(1)),
        text("Edit Oct 08").style(
            style()
                .font_size(14)
                .font_weight(500)
                .color(basic::MUTED_FOREGROUND),
        ),
        small_button("star", "Star"),
        actions(),
    ))
    .style(
        style()
            .height(56)
            .flex_shrink(0)
            .align_items(Align::Center)
            .gap(8)
            .padding_x(12),
    )
}

/// A 28 px button that shows an icon.
fn small_button(glyph: &'static str, name: &'static str) -> impl Element {
    button(name)
        .hide_label(true)
        .icon(icon(glyph))
        .size(ControlSize::Small)
        .variant(ButtonVariant::Ghost)
}

/// The page's actions: a sidebar's menu in a popover.
fn actions() -> impl IntoView {
    let dialog = dialog("Page actions", signal(false))
        .kind(DialogKind::Popover)
        .hide_title(true)
        .placement(Placement::Below.align(OverlayAlign::End))
        // The rows bring the padding.
        .flush(true)
        .style(style().width(224).border_radius(10))
        .content(|| {
            let last = ACTIONS.len() - 1;
            let groups = ACTIONS.into_iter().enumerate().map(|(at, group)| {
                let rows = group
                    .iter()
                    .map(|&(glyph, name)| sidebar_menu_button(name).icon(icon(glyph)))
                    .collect::<Vec<_>>();
                let line = if at == last { 0 } else { 1 };
                sidebar_group("Actions")
                    .hide_label(true)
                    .style(style().border_bottom(line, basic::BORDER))
                    .content(sidebar_menu(rows))
            });
            sidebar()
                .content(groups.collect::<Vec<_>>())
                .style(style().width(pct(100)).background(Color::TRANSPARENT))
        });
    dialog.attach(small_button("ellipsis", "Page actions"))
}
// end example
