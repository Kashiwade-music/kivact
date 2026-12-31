//! Catalog page of Spinner: sizes, and spinners in buttons, badges, fields and empty states.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::{badge, empty_state, input_group, spinner};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new(
        "spinner",
        "Spinner",
        "Components",
        include_str!("spinner.rs"),
    )
    .description("Turns while something is loading. It has the color of the text around it.")
    .usage("use kivact::prelude::*;\nuse kivact::ui::spinner;")
    .align(PreviewAlign::Fill)
    .example(Example::new(
        "basic",
        "Basic",
        "16 px large, or 24 px with ControlSize::Large.",
        sizes,
    ))
    .example(Example::new(
        "buttons",
        "In Buttons",
        "The icon of a button. A button with busy(true) shows a spinner by itself.",
        in_buttons,
    ))
    .example(Example::new(
        "badges",
        "In Badges",
        "The icon of a badge, 12 px large.",
        in_badges,
    ))
    .example(Example::new(
        "input-group",
        "In Input Group",
        "At the start of a field.",
        in_input_group,
    ))
    .example(
        Example::new(
            "empty",
            "In Empty State",
            "The icon of an empty state.",
            in_empty_state,
        )
        .wide(),
    )
}

// example: basic
fn sizes() -> impl IntoView {
    row((spinner(), spinner().size(ControlSize::Large)))
        .style(style().align_items(Align::Center).gap(24))
}
// end example

// example: buttons
fn in_buttons() -> impl IntoView {
    row((
        button("Submit").icon(spinner()),
        button("Disabled").icon(spinner()).disabled(true),
        button("Outline")
            .variant(ButtonVariant::Outline)
            .icon(spinner())
            .disabled(true),
        button("Loading...")
            .variant(ButtonVariant::Outline)
            .icon(spinner())
            .hide_label(true)
            .disabled(true),
    ))
    .style(style().flex_wrap(true).align_items(Align::Center).gap(16))
}
// end example

// example: badges
fn in_badges() -> impl IntoView {
    row((
        badge("Badge").icon(spinner()),
        badge("Badge")
            .variant(basic::BadgeVariant::Secondary)
            .icon(spinner()),
        badge("Badge")
            .variant(basic::BadgeVariant::Destructive)
            .icon(spinner()),
        badge("Badge")
            .variant(basic::BadgeVariant::Outline)
            .icon(spinner()),
    ))
    .style(
        style()
            .width(pct(100))
            .flex_wrap(true)
            .align_items(Align::Center)
            .justify_content(Justify::Center)
            .gap(16),
    )
}
// end example

// example: input-group
fn in_input_group() -> impl IntoView {
    let value = signal(String::new());
    field(
        "Input Group",
        input_group(text_input(value))
            .label("Input Group")
            .start(spinner()),
    )
}
// end example

// example: empty
fn in_empty_state() -> impl IntoView {
    empty_state("No projects yet")
        .icon(spinner())
        .description(
            "You haven't created any projects yet. Get started by creating your first project.",
        )
        .actions((
            row((
                button("Create project"),
                button("Import project").variant(ButtonVariant::Outline),
            ))
            .style(style().gap(8)),
            button("Learn more")
                .variant(ButtonVariant::Link)
                .end(icon("arrow-right"))
                .style(style().color(basic::MUTED_FOREGROUND)),
        ))
        .style(style().min_height(300))
}
// end example
