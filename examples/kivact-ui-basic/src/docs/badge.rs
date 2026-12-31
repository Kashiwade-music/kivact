//! Catalog page of Badge: variants, icons, spinners, pressable badges and custom colors.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::{Badge, badge, spinner};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("badge", "Badge", "Components", include_str!("badge.rs"))
        .description("A small label that shows a status or a category.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::badge;\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(
            Example::new("variants", "Variants", "BadgeVariant sets the look.", variants).wide(),
        )
        .example(
            Example::new(
                "icon-left",
                "Icon Left",
                "icon goes before the label, 12 px large.",
                icon_left,
            )
            .wide(),
        )
        .example(
            Example::new("icon-right", "Icon Right", "end goes after the label.", icon_right)
                .wide(),
        )
        .example(
            Example::new(
                "with-spinner",
                "With Spinner",
                "A spinner is an icon as any other: it takes the size and the color of the badge.",
                with_spinner,
            )
            .wide(),
        )
        .example(
            Example::new(
                "as-child",
                "asChild",
                "With on_press the badge takes the focus and reacts to the pointer, Enter and Space.",
                pressable,
            )
            .wide(),
        )
        .example(
            Example::new("long-text", "Long Text", "The label stays on one line.", long_text)
                .wide(),
        )
        .example(
            Example::new(
                "custom-colors",
                "Custom Colors",
                "style changes the colors of one badge.",
                custom_colors,
            )
            .wide(),
        )
}

/// One badge of each variant, changed by `with`.
fn every_variant(with: impl Fn(Badge) -> Badge) -> impl IntoView {
    use basic::BadgeVariant::{Default, Destructive, Ghost, Link, Outline, Secondary};
    let badges = [
        ("Default", Default),
        ("Secondary", Secondary),
        ("Destructive", Destructive),
        ("Outline", Outline),
        ("Ghost", Ghost),
        ("Link", Link),
    ]
    .map(|(label, variant)| with(badge(label).variant(variant)));
    row(Vec::from(badges)).style(style().flex_wrap(true).gap(8))
}

// example: variants
fn variants() -> impl IntoView {
    row((
        badge("Default"),
        badge("Secondary").variant(basic::BadgeVariant::Secondary),
        badge("Destructive").variant(basic::BadgeVariant::Destructive),
        badge("Outline").variant(basic::BadgeVariant::Outline),
        badge("Ghost").variant(basic::BadgeVariant::Ghost),
        badge("Link").variant(basic::BadgeVariant::Link),
    ))
    .style(style().flex_wrap(true).gap(8))
}
// end example

// example: icon-left
fn icon_left() -> impl IntoView {
    every_variant(|badge| badge.icon(icon("badge-check")))
}
// end example

// example: icon-right
fn icon_right() -> impl IntoView {
    every_variant(|badge| badge.end(icon("arrow-right")))
}
// end example

// example: with-spinner
fn with_spinner() -> impl IntoView {
    every_variant(|badge| badge.icon(spinner()))
}
// end example

// example: as-child
fn pressable() -> impl IntoView {
    let link = || badge("Link").end(icon("arrow-up-right")).on_press(|| ());
    row((
        link(),
        link().variant(basic::BadgeVariant::Secondary),
        link().variant(basic::BadgeVariant::Destructive),
        link().variant(basic::BadgeVariant::Ghost),
    ))
    .style(style().flex_wrap(true).gap(8))
}
// end example

// example: long-text
fn long_text() -> impl IntoView {
    row(badge("A badge with a lot of text to see how it wraps")
        .variant(basic::BadgeVariant::Secondary))
    .style(style().flex_wrap(true).gap(8))
}
// end example

// example: custom-colors
fn custom_colors() -> impl IntoView {
    /// A fill and a text color for the light theme, and a pair for the dark one.
    fn colors(light: (u32, u32), dark: (u32, u32)) -> impl Fn() -> Style {
        move || {
            let is_dark = use_theme().get().mode() == ThemeMode::Dark;
            let (fill, text) = if is_dark { dark } else { light };
            let (fill, text): (Color, Color) = (rgb(fill), rgb(text));
            style().background(fill).color(text)
        }
    }
    let solid = |fill, text| colors((fill, text), (fill, text));
    row((
        badge("Blue").style(solid(0x155dfc, 0xeff6ff)),
        badge("Green").style(solid(0x00a63e, 0xf0fdf4)),
        badge("Sky").style(solid(0x0084d1, 0xf0f9ff)),
        badge("Purple").style(solid(0x9810fa, 0xfaf5ff)),
        badge("Blue").style(colors((0xeff6ff, 0x1447e6), (0x162456, 0x8ec5ff))),
        badge("Green").style(colors((0xf0fdf4, 0x008236), (0x032e15, 0x7bf1a8))),
        badge("Sky").style(colors((0xf0f9ff, 0x0069a8), (0x052f4a, 0x74d4ff))),
        badge("Purple").style(colors((0xfaf5ff, 0x8200db), (0x3c0366, 0xdab2ff))),
        badge("Red").style(colors((0xfef2f2, 0xc10007), (0x460809, 0xffa2a2))),
    ))
    .style(style().flex_wrap(true).gap(8))
}
// end example
