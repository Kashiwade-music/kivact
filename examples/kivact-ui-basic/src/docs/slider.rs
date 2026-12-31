//! Catalog page of Slider: one, two and more thumbs, vertical, controlled and disabled.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::view::Orientation;
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("slider", "Slider", "Components", include_str!("slider.rs"))
        .description("An input where the user selects a value from within a given range.")
        .usage("use kivact::prelude::*;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "basic",
            "Basic",
            "Pass an f64 signal. The value changes when you press anywhere on the track, drag the thumb or press an arrow key.",
            basic,
        ))
        .example(Example::new(
            "range",
            "Range",
            "Pass an array of two signals for a minimum and a maximum. The thumbs do not cross, and dragging the filled part moves both.",
            range,
        ))
        .example(Example::new(
            "multiple",
            "Multiple Thumbs",
            "An array of any length has one thumb for each value.",
            multiple,
        ))
        .example(Example::new(
            "vertical",
            "Vertical",
            "Orientation::Vertical puts the minimum at the bottom. The slider fills the height of its parent, at least 160 px.",
            vertical,
        ))
        .example(Example::new(
            "controlled",
            "Controlled",
            "The signals are the values: read them anywhere, and write them to move the thumbs.",
            controlled,
        ))
        .example(Example::new(
            "disabled",
            "Disabled",
            "disabled(true) dims the slider and ignores the pointer, the keys and assistive technology.",
            disabled,
        ))
}

// example: basic
fn basic() -> impl IntoView {
    slider(signal(50.0)).label("Volume").step(1.0)
}
// end example

// example: range
fn range() -> impl IntoView {
    slider([signal(25.0), signal(50.0)])
        .label("Price")
        .step(5.0)
}
// end example

// example: multiple
fn multiple() -> impl IntoView {
    slider([signal(10.0), signal(20.0), signal(70.0)])
        .label("Color stops")
        .step(10.0)
}
// end example

// example: vertical
fn vertical() -> impl IntoView {
    let channel = |name, value| {
        slider(signal(value))
            .label(name)
            .orientation(Orientation::Vertical)
            .step(1.0)
    };
    row((channel("Bass", 50.0), channel("Treble", 25.0))).style(style().gap(24).height(160))
}
// end example

// example: controlled
fn controlled() -> impl IntoView {
    let (low, high) = (signal(0.3), signal(0.7));
    column((
        row((
            basic::label("Temperature"),
            text(move || format!("{:.1}, {:.1}", low.get(), high.get())).style(
                style()
                    .font_size(14)
                    .line_height(20.0 / 14.0)
                    .color(basic::MUTED_FOREGROUND),
            ),
        ))
        .style(
            style()
                .align_items(Align::Center)
                .justify_content(Justify::SpaceBetween)
                .gap(8),
        ),
        slider([low, high])
            .label("Temperature")
            .range(0.0..=1.0)
            .step(0.1),
    ))
    .style(style().width(pct(100)).gap(12))
}
// end example

// example: disabled
fn disabled() -> impl IntoView {
    slider(signal(50.0))
        .label("Volume")
        .step(1.0)
        .disabled(true)
}
// end example
