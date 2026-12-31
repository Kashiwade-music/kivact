//! Catalog page of Hover Card: the sides, one inside a dialog, and its timing.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::{HoverCard, hover_card};
use kivact::view::Placement;
use std::time::Duration;

pub(crate) fn page() -> Page {
    Page::new(
        "hover-card",
        "Hover Card",
        "Components",
        include_str!("hover_card.rs"),
    )
    .description(
        "A preview of what a link or a button leads to, shown while the pointer rests on it.",
    )
    .usage("use kivact::prelude::*;\nuse kivact::ui::hover_card;")
    .align(PreviewAlign::Fill)
    .example(
        Example::new(
            "sides",
            "Sides",
            "placement chooses the side of the trigger. The card stays while the pointer is on it.",
            sides,
        )
        .wide(),
    )
    .example(Example::new(
        "in-dialog",
        "In Dialog",
        "A hover card in a dialog.",
        in_dialog,
    ))
    .example(Example::new(
        "keyboard",
        "Keyboard Focus",
        "The card also opens when its trigger takes the focus. enabled turns it off.",
        keyboard,
    ))
}

// example: sides
fn sides() -> impl IntoView {
    let side = |name: &'static str, placement: Placement| {
        let line = format!(
            "This hover card appears on the {} side of the trigger.",
            name.to_lowercase()
        );
        preview(line)
            .placement(placement)
            .attach(button(name).variant(ButtonVariant::Outline))
    };
    row((
        side("Inline Start", Placement::Start),
        side("Left", Placement::Start),
        side("Top", Placement::Above),
        side("Bottom", Placement::Below),
        side("Right", Placement::End),
        side("Inline End", Placement::End),
    ))
    .style(
        style()
            .width(pct(100))
            .flex_wrap(true)
            .align_items(Align::Center)
            .justify_content(Justify::Center)
            .gap(8),
    )
}

/// A card that opens 100 ms after the pointer comes and closes 100 ms after
/// it goes.
fn preview(line: String) -> HoverCard {
    hover_card(move || {
        column((
            text("Hover Card").style(style().font_weight(500)),
            text(line.clone()),
        ))
        .style(style().gap(4))
    })
    .open_delay(Duration::from_millis(100))
    .close_delay(Duration::from_millis(100))
}
// end example

// example: in-dialog
fn in_dialog() -> impl IntoView {
    dialog("Hover Card Example", signal(false))
        .description("Hover over the button below to see the hover card.")
        .content(|| {
            let line = "This hover card appears inside a dialog. Hover over the button to see it.";
            row(preview(line.to_owned()).attach(button("Hover me").variant(ButtonVariant::Outline)))
        })
        .attach(button("Open Dialog").variant(ButtonVariant::Outline))
}
// end example

// example: keyboard
fn keyboard() -> impl IntoView {
    let enabled = signal(true);
    row((
        preview("Opened by the pointer or by the focus.".to_owned())
            .enabled(enabled)
            .attach(button("Focus me").variant(ButtonVariant::Outline)),
        switch("Show previews", enabled),
    ))
    .style(style().align_items(Align::Center).gap(16))
}
// end example
