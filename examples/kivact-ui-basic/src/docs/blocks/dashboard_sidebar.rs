//! The sidebar of the dashboard block.

use super::parts::user_avatar;
use kivact::prelude::*;
use kivact::ui::{sidebar, sidebar_action, sidebar_group, sidebar_menu, sidebar_menu_button};
use kivact::view::Placement;
use kivact_ui_basic as basic;

pub(crate) fn navigation() -> impl IntoView {
    let brand = sidebar_menu_button("Acme Inc.")
        .icon(icon("command").style(style().size(20, 20)))
        .content(text("Acme Inc.").style(style().font_size(16).font_weight(600)));
    sidebar()
        .header(sidebar_menu(brand))
        .content((main_menu(), documents(), more_links()))
        .footer(user())
}

fn rows(items: &[(&'static str, &'static str)]) -> impl IntoView + use<> {
    items
        .iter()
        .map(|&(glyph, name)| sidebar_menu_button(name).icon(icon(glyph)))
        .collect::<Vec<_>>()
}

fn main_menu() -> impl IntoView {
    let create = row((
        button("Quick Create").icon(icon("circle-plus")).style(
            style()
                .flex_grow(1)
                .justify_content(Justify::Start)
                .gap(8)
                .padding_x(8)
                .font_weight(400),
        ),
        button("Inbox")
            .hide_label(true)
            .icon(icon("mail"))
            .variant(ButtonVariant::Outline),
    ));
    let pages = rows(&[
        ("layout-dashboard", "Dashboard"),
        ("list", "Lifecycle"),
        ("chart-bar", "Analytics"),
        ("folder", "Projects"),
        ("users", "Team"),
    ]);
    sidebar_group("Main").hide_label(true).content(
        column((
            create.style(style().gap(8).align_items(Align::Center)),
            sidebar_menu(pages),
        ))
        .style(style().gap(8)),
    )
}

fn documents() -> impl IntoView {
    let actions = || {
        menu(
            "More",
            vec![
                MenuEntry::item("open", "Open").with_icon("folder"),
                MenuEntry::item("share", "Share").with_icon("share"),
                MenuEntry::separator(),
                MenuEntry::item("delete", "Delete")
                    .with_icon("trash-2")
                    .destructive(true),
            ],
        )
        .placement(Placement::End)
    };
    let document = |(glyph, name)| {
        sidebar_menu_button(name)
            .icon(icon(glyph))
            .action(
                sidebar_action("More")
                    .icon(icon("ellipsis"))
                    .menu(actions()),
            )
            .action_on_hover(true)
    };
    let list = [
        ("database", "Data Library"),
        ("file-chart-column", "Reports"),
        ("file", "Word Assistant"),
    ];
    let muted = || style().color(basic::SIDEBAR_FOREGROUND.with_alpha(0.7));
    let more = sidebar_menu_button("More")
        .icon(icon("ellipsis").style(muted()))
        .content(text("More").style(muted()));
    sidebar_group("Documents").content(sidebar_menu((
        list.into_iter().map(document).collect::<Vec<_>>(),
        more,
    )))
}

fn more_links() -> impl IntoView {
    sidebar_group("More")
        .hide_label(true)
        .style(style().margin_top(kivact::style::auto()))
        .content(sidebar_menu(rows(&[
            ("settings-2", "Settings"),
            ("circle-help", "Get Help"),
            ("search", "Search"),
        ])))
}

fn user() -> impl IntoView {
    let account = menu(
        "Account",
        vec![
            MenuEntry::item("account", "Account").with_icon("circle-user-round"),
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
            .end(icon("ellipsis-vertical"))
            .menu(account),
    )
}
