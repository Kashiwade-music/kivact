//! Catalog page of Checkbox: label, description, states, cards, a table and a group.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::{
    ControlSide, FieldOrientation, FieldVariant, table, table_body, table_cell, table_head,
    table_header, table_row,
};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("checkbox", "Checkbox", "Components", include_str!("checkbox.rs"))
        .description("A box that is on or off. It is the standard kivact::ui::checkbox in the Lyra look; the caller's signal holds the state.")
        .usage("use kivact::prelude::*;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "basic",
            "Basic",
            "Pass a label and a bool signal. A click or Space turns it over.",
            basic,
        ))
        .example(Example::new(
            "description",
            "With Description",
            "A horizontal field with the check box at the start puts the description under the label.",
            description,
        ))
        .example(Example::new(
            "invalid",
            "Invalid",
            "invalid colors the border, the ring and the label, and assistive technology hears it too.",
            invalid,
        ))
        .example(Example::new(
            "disabled",
            "Disabled",
            "A disabled check box is drawn faint and cannot be operated.",
            disabled,
        ))
        .example(Example::new(
            "title",
            "With Title",
            "FieldVariant::Card makes the whole field pressable; selected tints it while the box is checked.",
            with_title,
        ))
        .example(Example::new(
            "table",
            "In Table",
            "hide_label leaves only the box. The box in the header is derived from the selected rows.",
            in_table,
        ))
        .example(Example::new(
            "group",
            "Group",
            "One field can hold several check boxes.",
            group,
        ))
        .example(Example::new(
            "select-all",
            "Select All",
            "indeterminate shows that only some of the items are selected. The state of the parent is derived from the signals of the children.",
            select_all,
        ))
}

// example: basic
fn basic() -> impl IntoView {
    checkbox("Accept terms and conditions", signal(false))
}
// end example

// example: description
fn description() -> impl IntoView {
    field(
        "Accept terms and conditions",
        checkbox("Accept terms and conditions", signal(true)),
    )
    .hint("By clicking this checkbox, you agree to the terms and conditions.")
    .orientation(FieldOrientation::Horizontal)
    .control_side(ControlSide::Start)
}
// end example

// example: invalid
fn invalid() -> impl IntoView {
    checkbox("Accept terms and conditions", signal(false)).invalid(true)
}
// end example

// example: disabled
fn disabled() -> impl IntoView {
    checkbox("Enable notifications", signal(false)).disabled(true)
}
// end example

// example: title
fn with_title() -> impl IntoView {
    let card = |on: Signal<bool>| {
        field("Enable notifications", checkbox("Enable notifications", on))
            .hint("You can enable or disable notifications at any time.")
            .orientation(FieldOrientation::Horizontal)
            .control_side(ControlSide::Start)
            .variant(FieldVariant::Card)
            .selected(on)
    };
    basic::field_group((card(signal(true)), card(signal(false)).disabled(true)))
}
// end example

// example: table
fn in_table() -> impl IntoView {
    let people = [
        ("Sarah Chen", "sarah.chen@example.com", "Admin"),
        ("Marcus Rodriguez", "marcus.rodriguez@example.com", "User"),
        ("Priya Patel", "priya.patel@example.com", "User"),
        ("David Kim", "david.kim@example.com", "Editor"),
    ];
    let selected = signal(vec!["Sarah Chen"]);
    let all = binding(
        move || selected.with(|names| names.len() == people.len()),
        move |on| {
            selected.set(if on {
                people.iter().map(|person| person.0).collect()
            } else {
                Vec::new()
            });
        },
    );
    let rows = people.map(|(name, email, role)| {
        let on = binding(
            move || selected.with(|names| names.contains(&name)),
            move |on| {
                selected.update(|names| {
                    names.retain(|other| *other != name);
                    if on {
                        names.push(name);
                    }
                });
            },
        );
        table_row((
            table_cell(checkbox(format!("Select {name}"), on).hide_label(true))
                .width(24)
                .style(style().padding_right(0)),
            table_cell(text(name).style(style().font_weight(500))),
            table_cell(email),
            table_cell(role),
        ))
        .selected(on)
    });
    table((
        table_header(table_row((
            table_head(checkbox("Select all", all).hide_label(true))
                .width(24)
                .style(style().padding_right(0)),
            table_head("Name"),
            table_head("Email"),
            table_head("Role"),
        ))),
        table_body(Vec::from(rows)),
    ))
}
// end example

// example: group
fn group() -> impl IntoView {
    field(
        "Show these items on the desktop:",
        column((
            checkbox("Hard disks", signal(false)),
            checkbox("External disks", signal(false)),
            checkbox("CDs, DVDs, and iPods", signal(false)),
            checkbox("Connected servers", signal(false)),
        ))
        .style(style().gap(8)),
    )
}
// end example

// example: select-all
fn select_all() -> impl IntoView {
    let items = [signal(true), signal(false), signal(false)];
    let count = move || items.iter().filter(|item| item.get()).count();
    let all = binding(
        move || count() == items.len(),
        move |on: bool| items.iter().for_each(|item| item.set(on)),
    );
    column((
        checkbox("Select all", all).indeterminate(move || count() > 0 && count() < items.len()),
        column((
            checkbox("Desktop", items[0]),
            checkbox("Documents", items[1]),
            checkbox("Downloads", items[2]),
        ))
        .style(style().gap(12).padding_left(24)),
    ))
    .style(style().gap(12))
}
// end example
