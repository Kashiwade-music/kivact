//! Block sidebar-09: a column of icons beside the list it chooses.

use super::parts::{divider, placeholder_rows, trail, user_avatar};
use super::sidebar_parts::brand_mark;
use kivact::prelude::*;
use kivact::ui::{
    SidebarCollapsible, sidebar, sidebar_group, sidebar_input, sidebar_menu, sidebar_menu_button,
    sidebar_provider, sidebar_trigger, use_sidebar,
};
use kivact::view::Placement;
use kivact_ui_basic as basic;

// example: sidebar-09
/// A message: the sender, the time, the subject and the start of the text.
type Mail = [&'static str; 4];

const BOXES: [(&str, &str); 5] = [
    ("inbox", "Inbox"),
    ("file", "Drafts"),
    ("send", "Sent"),
    ("archive-x", "Junk"),
    ("trash-2", "Trash"),
];

const MAILS: [Mail; 8] = [
    [
        "William Smith",
        "09:34 AM",
        "Meeting Tomorrow",
        "Hi team, just a reminder about our meeting tomorrow at 10 AM.\nPlease come prepared with your project updates.",
    ],
    [
        "Alice Smith",
        "Yesterday",
        "Re: Project Update",
        "Thanks for the update. The progress looks great so far.\nLet's schedule a call to discuss the next steps.",
    ],
    [
        "Bob Johnson",
        "2 days ago",
        "Weekend Plans",
        "Hey everyone! I'm thinking of organizing a team outing this weekend.\nWould you be interested in a hiking trip or a beach day?",
    ],
    [
        "Emily Davis",
        "2 days ago",
        "Re: Question about Budget",
        "I've reviewed the budget numbers you sent over.\nCan we set up a quick call to discuss some potential adjustments?",
    ],
    [
        "Michael Wilson",
        "1 week ago",
        "Important Announcement",
        "Please join us for an all-hands meeting this Friday at 3 PM.\nWe have some exciting news to share about the company's future.",
    ],
    [
        "Sarah Brown",
        "1 week ago",
        "Re: Feedback on Proposal",
        "Thank you for sending over the proposal. I've reviewed it and have some thoughts.\nCould we schedule a meeting to discuss my feedback in detail?",
    ],
    [
        "David Lee",
        "1 week ago",
        "New Project Idea",
        "I've been brainstorming and came up with an interesting project concept.\nDo you have time this week to discuss its potential impact and feasibility?",
    ],
    [
        "Olivia Wilson",
        "1 week ago",
        "Vacation Plans",
        "Just a heads up that I'll be taking a two-week vacation next month.\nI'll make sure all my projects are up to date before I leave.",
    ],
];

pub(super) fn block() -> impl IntoView {
    let header = row((
        sidebar_trigger().style(style().margin_left(-4)),
        divider(),
        row(trail(&["All Inboxes"], "Inbox")).style(style().margin_left(8)),
    ));
    let page = column((
        header.style(
            style()
                .flex_shrink(0)
                .align_items(Align::Center)
                .gap(8)
                .padding(16)
                .border_bottom(1, basic::BORDER),
        ),
        placeholder_rows(),
    ));
    sidebar_provider(
        signal(true),
        navigation,
        page.style(style().height(pct(100))),
    )
    .collapsible(SidebarCollapsible::Icon)
    .width(350.0)
}

/// Two columns in one sidebar: closing it leaves the icons.
fn navigation() -> impl IntoView {
    let shown = signal("Inbox");
    let list = sidebar()
        .header(list_header(shown))
        .content(
            column(MAILS.map(mail_row).into_iter().collect::<Vec<_>>())
                .style(style().padding_y(8).border_top(1, basic::SIDEBAR_BORDER)),
        )
        .style(style().flex_grow(1).flex_basis(0).min_width(0));
    let columns = row((
        boxes(shown).style(style().width(49).border_right(1, basic::SIDEBAR_BORDER)),
        list,
    ));
    sidebar().content(columns.style(style().height(pct(100))))
}

/// The column of icons; a press on one opens its list.
fn boxes(shown: Signal<&'static str>) -> impl Element {
    let handle = use_sidebar();
    let rows = BOXES.map(|(glyph, name)| {
        sidebar_menu_button(name)
            .icon(icon(glyph))
            .active(move || shown.get() == name)
            .on_press(move || {
                shown.set(name);
                if let Some(sidebar) = handle {
                    sidebar.show();
                }
            })
    });
    sidebar()
        .icon_only(true)
        .header(sidebar_menu(
            sidebar_menu_button("Acme Inc")
                .size(ControlSize::Large)
                .icon(brand_mark("terminal")),
        ))
        .content(
            sidebar_group("Mailboxes")
                .hide_label(true)
                .content(sidebar_menu(rows.into_iter().collect::<Vec<_>>())),
        )
        .footer(sidebar_menu(
            sidebar_menu_button("shadcn")
                .size(ControlSize::Large)
                .icon(user_avatar())
                .menu(
                    menu(
                        "Account",
                        vec![MenuEntry::item("logout", "Log out").with_icon("log-out")],
                    )
                    .placement(Placement::End),
                ),
        ))
}

fn list_header(shown: Signal<&'static str>) -> impl IntoView {
    let title = text(move || shown.get()).style(
        style()
            .font_size(16)
            .line_height(1.5)
            .font_weight(500)
            .color(basic::FOREGROUND),
    );
    let unread = row((
        text("Unreads").style(style().font_size(14)),
        switch("Unreads", signal(false)).hide_label(true),
    ));
    column((
        row((
            title,
            unread.style(style().gap(8).align_items(Align::Center)),
        ))
        .style(
            style()
                .justify_content(Justify::SpaceBetween)
                .align_items(Align::Center),
        ),
        sidebar_input(signal(String::new()))
            .label("Search mail")
            .placeholder("Type to search..."),
    ))
    .style(style().gap(14).padding(8))
}

fn mail_row([sender, time, subject, start]: Mail) -> impl IntoView {
    column((
        row((
            text(sender),
            text(time).style(style().font_size(12).line_height(4.0 / 3.0)),
        ))
        .style(
            style()
                .justify_content(Justify::SpaceBetween)
                .align_items(Align::Center),
        ),
        text(subject).style(style().font_weight(500)),
        text(start).style(
            style()
                .width(260)
                .font_size(12)
                .line_height(4.0 / 3.0)
                .line_clamp(2),
        ),
    ))
    .role(Role::Link)
    .name(subject)
    .focusable(true)
    .on_press(|| {})
    .style(|| {
        style()
            .gap(8)
            .padding(16)
            .font_size(14)
            .line_height(1.25)
            .border_bottom(1, basic::SIDEBAR_BORDER)
            .hover(
                style()
                    .background(basic::SIDEBAR_ACCENT)
                    .color(basic::SIDEBAR_ACCENT_FOREGROUND),
            )
            .focus_visible(style().outline(2, basic::SIDEBAR_RING))
    })
}
// end example
