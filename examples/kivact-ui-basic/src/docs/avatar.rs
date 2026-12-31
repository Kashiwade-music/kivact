//! Catalog page of Avatar: sizes, status marks, groups and an empty state with a group.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::interaction::Tone;
use kivact::prelude::*;
use kivact::style::Filter;
use kivact::ui::{Avatar, avatar, avatar_group, empty_state};
use kivact::view::Asset;
use kivact_ui_basic as basic;

/// The picture of every person on this page.
const FACE: &[u8] = include_bytes!("../../assets/images/avatar.png");

pub(crate) fn page() -> Page {
    Page::new("avatar", "Avatar", "Components", include_str!("avatar.rs"))
        .description("The picture of a person, or their initials while there is no picture.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::{avatar, avatar_group};")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "sizes",
            "Sizes",
            "The sizes are 24, 32 and 40 px. An avatar without src shows the initials.",
            sizes,
        ))
        .example(Example::new(
            "badge",
            "Badge",
            "status puts a mark in the color of a tone at the corner. It is read with the name.",
            with_status,
        ))
        .example(Example::new(
            "badge-icon",
            "Badge with Icon",
            "status_icon puts an icon in the mark. The mark of a small avatar has no room for it.",
            with_status_icon,
        ))
        .example(Example::new(
            "group",
            "Group",
            "avatar_group overlaps its avatars and sets their size.",
            group,
        ))
        .example(Example::new(
            "group-count",
            "Group with Count",
            "total is the number of people. The group counts those without an avatar.",
            group_with_count,
        ))
        .example(Example::new(
            "group-icon-count",
            "Group with Icon Count",
            "overflow_content shows a view in place of the count.",
            group_with_icon,
        ))
        .example(Example::new(
            "in-empty",
            "In Empty",
            "The media of an empty state takes a group.",
            in_empty,
        ))
}

/// Two rows of avatars, as each example of this page has them.
fn two_rows(first: impl IntoView, second: impl IntoView) -> impl IntoView {
    let line = |avatars: View| {
        row(avatars).style(style().flex_wrap(true).align_items(Align::Center).gap(8))
    };
    column((line(first.into_view()), line(second.into_view()))).style(style().gap(24))
}

// example: sizes
fn sizes() -> impl IntoView {
    let letters = || avatar("shadcn").initials("CN");
    let picture = || letters().src(Some(Asset::from(FACE)));
    two_rows(
        (
            picture().size(ControlSize::Small),
            picture(),
            picture().size(ControlSize::Large),
        ),
        (
            letters().size(ControlSize::Small),
            letters(),
            letters().size(ControlSize::Large),
        ),
    )
}
// end example

// example: badge
fn with_status() -> impl IntoView {
    let letters = || {
        avatar("jorgezreik")
            .initials("JZ")
            .status(Some(Tone::Accent))
    };
    let picture = || letters().src(Some(Asset::from(FACE)));
    two_rows(
        (
            picture().size(ControlSize::Small),
            picture(),
            picture().size(ControlSize::Large),
        ),
        (
            letters().size(ControlSize::Small),
            letters(),
            letters().size(ControlSize::Large),
        ),
    )
}
// end example

// example: badge-icon
fn with_status_icon() -> impl IntoView {
    let letters = || avatar("pranathip").initials("PP");
    let picture = || {
        letters()
            .src(Some(Asset::from(FACE)))
            .status_icon(icon("plus"))
    };
    let checked = || letters().status_icon(icon("check"));
    two_rows(
        (
            picture().size(ControlSize::Small),
            picture(),
            picture().size(ControlSize::Large),
        ),
        (
            checked().size(ControlSize::Small),
            checked(),
            checked().size(ControlSize::Large),
        ),
    )
}
// end example

/// The three people of the group examples.
fn people() -> [Avatar; 3] {
    let person = |name, initials| avatar(name).initials(initials).src(Some(Asset::from(FACE)));
    [
        person("shadcn", "CN"),
        person("maxleiter", "LR"),
        person("evilrabbit", "ER"),
    ]
}

// example: group
fn group() -> impl IntoView {
    let team = |size| avatar_group(Vec::from(people())).size(size);
    column((
        team(ControlSize::Small),
        team(ControlSize::Medium),
        team(ControlSize::Large),
    ))
    .style(style().gap(24))
}
// end example

// example: group-count
fn group_with_count() -> impl IntoView {
    let team = |size| avatar_group(Vec::from(people())).size(size).total(6usize);
    column((
        team(ControlSize::Small),
        team(ControlSize::Medium),
        team(ControlSize::Large),
    ))
    .style(style().gap(24))
}
// end example

// example: group-icon-count
fn group_with_icon() -> impl IntoView {
    let gray = |person: Avatar| person.style(style().filter(Filter::new().grayscale(1)));
    let team = |people: [Avatar; 3], size| {
        avatar_group(Vec::from(people))
            .size(size)
            .total(6usize)
            .overflow_content(|_| icon("plus").style(style().size(20, 20)))
    };
    column((
        team(people(), ControlSize::Small),
        team(people(), ControlSize::Medium),
        team(people().map(gray), ControlSize::Large),
    ))
    .style(style().gap(24))
}
// end example

// example: in-empty
fn in_empty() -> impl IntoView {
    let gray = |person: Avatar| person.style(style().filter(Filter::new().grayscale(1)));
    let team = avatar_group(Vec::from(people().map(gray)))
        .size(ControlSize::Large)
        .total(6usize)
        .overflow_content(|_| icon("plus").style(style().size(20, 20)));
    empty_state("No Team Members")
        .media(team)
        .description("Invite your team to collaborate on this project.")
        .actions(button("Invite Members").icon(icon("plus")))
        .style(style().border(1, basic::BORDER))
}
// end example
