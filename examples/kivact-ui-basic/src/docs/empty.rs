//! Catalog page of Empty: messages with actions, a search field, an icon and backgrounds.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::{Button, InputGroup, empty_state, input_group, kbd_key, link_span, link_text};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("empty", "Empty", "Components", include_str!("empty.rs"))
        .description("Says that there is nothing to show, and what the user can do next.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::empty_state;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "basic",
            "Basic",
            "The argument is the title. actions takes one view or a tuple, one below the other.",
            basic_message,
        ))
        .example(Example::new(
            "muted",
            "With Muted Background",
            "style gives the region a background.",
            muted,
        ))
        .example(Example::new(
            "border",
            "With Border",
            "A border on an empty state is dashed.",
            bordered,
        ))
        .example(Example::new(
            "icon",
            "With Icon",
            "icon draws an icon in a muted box above the title. media takes any other view.",
            with_icon,
        ))
        .example(Example::new(
            "muted-alt",
            "With Muted Background Alt",
            "Half of the muted color.",
            muted_alt,
        ))
        .example(Example::new(
            "in-card",
            "In Card",
            "The icon, the message and the actions together.",
            in_card,
        ))
}

/// "Learn more" as a muted link.
fn learn_more() -> Button {
    button("Learn more")
        .variant(ButtonVariant::Link)
        .end(icon("arrow-up-right"))
        .style(style().color(basic::MUTED_FOREGROUND))
}

/// The search field of the two "Not Found" messages.
fn page_search() -> InputGroup {
    let query = signal(String::new());
    input_group(text_input(query).placeholder("Try searching for pages..."))
        .label("Search pages")
        .start(icon("circle-dashed"))
        .end(kbd_key("/"))
        .style(style().width(pct(75)))
}

/// "Need help?" under the search field.
fn need_help() -> impl IntoView {
    link_text(("Need help? ", link_span("Contact support", || {})))
        .style(style().line_height(1.625).color(basic::MUTED_FOREGROUND))
}

// example: basic
fn basic_message() -> impl IntoView {
    empty_state("No projects yet")
        .description(
            "You haven't created any projects yet. Get started by creating your first project.",
        )
        .actions((
            row((
                button("Create project"),
                button("Import project").variant(ButtonVariant::Outline),
            ))
            .style(style().gap(8)),
            learn_more(),
        ))
}
// end example

// example: muted
fn muted() -> impl IntoView {
    empty_state("No results found")
        .description("No results found for your search. Try adjusting your search terms.")
        .actions((button("Try again"), learn_more()))
        .style(style().background(basic::MUTED))
}
// end example

// example: border
fn bordered() -> impl IntoView {
    empty_state("404 - Not Found")
        .description(
            "The page you're looking for doesn't exist. Try searching for what you need below.",
        )
        .actions((page_search(), need_help()))
        .style(style().border(1, basic::BORDER))
}
// end example

// example: icon
fn with_icon() -> impl IntoView {
    empty_state("Nothing to see here")
        .icon(icon("folder"))
        .description_content(link_text((
            "No posts have been created yet. Get started by ",
            link_span("creating your first post", || {}),
            ".",
        )))
        .actions(
            button("New Post")
                .variant(ButtonVariant::Outline)
                .icon(icon("plus")),
        )
        .style(style().border(1, basic::BORDER))
}
// end example

// example: muted-alt
fn muted_alt() -> impl IntoView {
    empty_state("404 - Not Found")
        .description(
            "The page you're looking for doesn't exist. Try searching for what you need below.",
        )
        .actions((page_search(), need_help()))
        .style(style().background(basic::MUTED.with_alpha(0.5)))
}
// end example

// example: in-card
fn in_card() -> impl IntoView {
    empty_state("No projects yet")
        .icon(icon("folder"))
        .description(
            "You haven't created any projects yet. Get started by creating your first project.",
        )
        .actions((
            row((
                button("Create project"),
                button("Import project").variant(ButtonVariant::Outline),
            ))
            .style(style().gap(8)),
            learn_more(),
        ))
}
// end example
