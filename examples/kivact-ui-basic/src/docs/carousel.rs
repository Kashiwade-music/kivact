//! Catalog page of Carousel: one or more slides at a time, the gap, vertical and endless.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::{Card, CarouselAlign, card, carousel};
use kivact::view::Orientation;
use std::time::Duration;

pub(crate) fn page() -> Page {
    Page::new(
        "carousel",
        "Carousel",
        "Components",
        include_str!("carousel.rs"),
    )
    .description("Shows a row of slides a part at a time. The buttons and the arrow keys move it.")
    .usage("use kivact::prelude::*;\nuse kivact::ui::carousel;")
    .align(PreviewAlign::Fill)
    .example(
        Example::new(
            "basic",
            "Basic",
            "The first argument is the signal with the index of the current slide.",
            one_at_a_time,
        ).centered()
        .wide(),
    )
    .example(
        Example::new(
            "multiple",
            "Multiple",
            "items_per_view shows more slides at once.",
            three_at_a_time,
        ).centered()
        .wide(),
    )
    .example(
        Example::new(
            "gap",
            "With Gap",
            "gap changes the room between the slides, 16 px otherwise.",
            with_gap,
        ).centered()
        .wide(),
    )
    .example(Example::new(
        "vertical",
        "Vertical",
        "Slides from top to bottom, with the buttons above and below. Give the carousel a height.",
        vertical,
    ).centered())
    .example(Example::new(
        "looping",
        "Looping",
        "After the last slide comes the first one again.",
        looping,
    ).centered())
    .example(
        Example::new(
            "align",
            "Alignment",
            "align puts the current slide at the start, in the middle or at the end of the view.",
            aligned,
        )
        .wide(),
    )
    .example(Example::new(
        "autoplay",
        "Autoplay",
        "autoplay moves on after each interval. It rests while the pointer or the focus is in the carousel, and does nothing under reduced motion. button_variant and button_size change the two buttons.",
        autoplay,
    ).centered())
}

/// A square card with a number.
fn slide(number: usize, font_size: f64) -> Card {
    let number = text(number.to_string()).style(
        style()
            .font_size(font_size)
            .line_height(1.2)
            .font_weight(600),
    );
    card(
        row(number).style(
            style()
                .aspect_ratio(1)
                .margin_bottom(16)
                .align_items(Align::Center)
                .justify_content(Justify::Center),
        ),
    )
    .flush(true)
    .style(style().margin(4))
}

/// Five slides with their numbers.
fn slides(font_size: f64) -> Vec<Card> {
    (1..=5).map(|number| slide(number, font_size)).collect()
}

// example: basic
fn one_at_a_time() -> impl IntoView {
    carousel(signal(0usize), slides(36.0)).style(style().width(pct(100)).max_width(384))
}
// end example

// example: multiple
fn three_at_a_time() -> impl IntoView {
    carousel(signal(0usize), slides(30.0))
        .items_per_view(3.0)
        .style(style().width(pct(100)).max_width(384))
}
// end example

// example: gap
fn with_gap() -> impl IntoView {
    carousel(signal(0usize), slides(24.0))
        .items_per_view(2.0)
        .gap(4.0)
        .style(style().width(pct(100)).max_width(384))
}
// end example

// example: vertical
fn vertical() -> impl IntoView {
    carousel(signal(0usize), slides(30.0))
        .orientation(Orientation::Vertical)
        .style(style().size(200, 232).margin_y(48))
}
// end example

// example: looping
fn looping() -> impl IntoView {
    carousel(signal(0usize), slides(30.0))
        .looping(true)
        .style(style().width(200))
}
// end example

// example: align
fn aligned() -> impl IntoView {
    carousel(signal(2usize), slides(24.0))
        .items_per_view(3.0)
        .align(CarouselAlign::Center)
        .style(
            style()
                .width(pct(100))
                .max_width(384)
                .align_self(Align::Center),
        )
}
// end example

// example: autoplay
fn autoplay() -> impl IntoView {
    carousel(signal(0usize), slides(30.0))
        .autoplay(Duration::from_secs(2))
        .button_variant(ButtonVariant::Ghost)
        .button_size(ControlSize::Medium)
        .style(style().width(200))
}
// end example
