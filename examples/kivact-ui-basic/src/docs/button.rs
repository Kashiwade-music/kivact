//! Catalog page of Button: every variant in every size, with icons, invalid and busy.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use std::time::Duration;

pub(crate) fn page() -> Page {
    Page::new("button", "Button", "Components", include_str!("button.rs"))
        .description("A button that runs an action. It is the standard kivact::ui::button in the Lyra look, with a variant, a size, an icon and a loading state.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::ControlSize;")
        .align(PreviewAlign::Fill)
        .example(
            Example::new(
                "variants",
                "Variants & Sizes",
                "Choose the look with variant: Primary is the default, and Danger is shadcn's destructive. The sizes ExtraSmall, Small, Medium and Large are 24, 28, 32 and 36 px high.",
                variants,
            )
            .wide(),
        )
        .example(
            Example::new(
                "icon-right",
                "Icon Right",
                "end puts a view after the label. The padding on that side is 2 px smaller.",
                icon_right,
            )
            .wide(),
        )
        .example(
            Example::new(
                "icon-left",
                "Icon Left",
                "icon puts an icon before the label.",
                icon_left,
            )
            .wide(),
        )
        .example(
            Example::new(
                "icon-only",
                "Icon Only",
                "hide_label makes the button square. The label is still its name for assistive technology.",
                icon_only,
            )
            .wide(),
        )
        .example(
            Example::new(
                "invalid",
                "Invalid States",
                "invalid draws the border and the ring in the destructive color.",
                invalid,
            )
            .wide(),
        )
        .example(
            Example::new(
                "examples",
                "Examples",
                "Buttons side by side in a row with a gap.",
                examples,
            )
            .wide(),
        )
        .example(Example::new(
            "loading",
            "Loading",
            "While busy is true the button shows a spinner and cannot be pressed. A press makes it busy for 2 seconds.",
            loading,
        ))
        .example(Example::new(
            "disabled",
            "Disabled",
            "A disabled button is drawn faint and cannot be pressed.",
            disabled,
        ))
}

// example: variants
fn variants() -> impl IntoView {
    let line = |size| {
        let look = |label, variant| button(label).variant(variant).size(size);
        row((
            look("Default", ButtonVariant::Primary),
            look("Secondary", ButtonVariant::Secondary),
            look("Outline", ButtonVariant::Outline),
            look("Ghost", ButtonVariant::Ghost),
            look("Destructive", ButtonVariant::Danger),
            look("Link", ButtonVariant::Link),
        ))
        .style(style().gap(8).flex_wrap(true))
    };
    column((
        line(ControlSize::ExtraSmall),
        line(ControlSize::Small),
        line(ControlSize::Medium),
        line(ControlSize::Large),
    ))
    .style(style().gap(24))
}
// end example

// example: icon-right
fn icon_right() -> impl IntoView {
    let line = |size| {
        let look = |label, variant| {
            button(label)
                .variant(variant)
                .size(size)
                .end(icon("arrow-right"))
        };
        row((
            look("Default", ButtonVariant::Primary),
            look("Secondary", ButtonVariant::Secondary),
            look("Outline", ButtonVariant::Outline),
            look("Ghost", ButtonVariant::Ghost),
            look("Destructive", ButtonVariant::Danger),
            look("Link", ButtonVariant::Link),
        ))
        .style(style().gap(8).flex_wrap(true))
    };
    column((
        line(ControlSize::ExtraSmall),
        line(ControlSize::Small),
        line(ControlSize::Medium),
        line(ControlSize::Large),
    ))
    .style(style().gap(24))
}
// end example

// example: icon-left
fn icon_left() -> impl IntoView {
    let line = |size| {
        let look = |label, variant| {
            button(label)
                .variant(variant)
                .size(size)
                .icon(icon("circle-arrow-left"))
        };
        row((
            look("Default", ButtonVariant::Primary),
            look("Secondary", ButtonVariant::Secondary),
            look("Outline", ButtonVariant::Outline),
            look("Ghost", ButtonVariant::Ghost),
            look("Destructive", ButtonVariant::Danger),
            look("Link", ButtonVariant::Link),
        ))
        .style(style().gap(8).flex_wrap(true))
    };
    column((
        line(ControlSize::ExtraSmall),
        line(ControlSize::Small),
        line(ControlSize::Medium),
        line(ControlSize::Large),
    ))
    .style(style().gap(24))
}
// end example

// example: icon-only
fn icon_only() -> impl IntoView {
    let line = |size| {
        let look = |label, variant| {
            button(label)
                .variant(variant)
                .size(size)
                .icon(icon("arrow-right"))
                .hide_label(true)
        };
        row((
            look("Default", ButtonVariant::Primary),
            look("Secondary", ButtonVariant::Secondary),
            look("Outline", ButtonVariant::Outline),
            look("Ghost", ButtonVariant::Ghost),
            look("Destructive", ButtonVariant::Danger),
            look("Link", ButtonVariant::Link),
        ))
        .style(style().gap(8).flex_wrap(true))
    };
    column((
        line(ControlSize::ExtraSmall),
        line(ControlSize::Small),
        line(ControlSize::Medium),
        line(ControlSize::Large),
    ))
    .style(style().gap(24))
}
// end example

// example: invalid
fn invalid() -> impl IntoView {
    let line = |size| {
        let look = |label, variant| button(label).variant(variant).size(size).invalid(true);
        row((
            look("Default", ButtonVariant::Primary),
            look("Secondary", ButtonVariant::Secondary),
            look("Outline", ButtonVariant::Outline),
            look("Ghost", ButtonVariant::Ghost),
            look("Destructive", ButtonVariant::Danger),
            look("Link", ButtonVariant::Link),
        ))
        .style(style().gap(8).flex_wrap(true))
    };
    column((
        line(ControlSize::ExtraSmall),
        line(ControlSize::Small),
        line(ControlSize::Medium),
        line(ControlSize::Large),
    ))
    .style(style().gap(24))
}
// end example

// example: examples
fn examples() -> impl IntoView {
    let pair = style().gap(8).align_items(Align::Center);
    row((
        row((
            button("Cancel").variant(ButtonVariant::Outline),
            button("Submit").end(icon("arrow-right")),
        ))
        .style(pair.clone()),
        row((
            button("Delete").variant(ButtonVariant::Danger),
            button("Next").icon(icon("arrow-right")).hide_label(true),
        ))
        .style(pair),
        button("Link"),
    ))
    .style(style().gap(16).align_items(Align::Center))
}
// end example

// example: loading
fn loading() -> impl IntoView {
    let busy = signal(false);
    row((
        button("Please wait")
            .variant(ButtonVariant::Outline)
            .busy(true),
        button("Save changes").busy(busy).on_press(move || {
            busy.set(true);
            spawn::<()>(async move {
                sleep(Duration::from_secs(2)).await;
                busy.set(false);
            });
        }),
    ))
    .style(style().gap(8))
}
// end example

// example: disabled
fn disabled() -> impl IntoView {
    row((
        button("Default").disabled(true),
        button("Outline")
            .variant(ButtonVariant::Outline)
            .disabled(true),
        button("Secondary")
            .variant(ButtonVariant::Secondary)
            .disabled(true),
        button("Destructive")
            .variant(ButtonVariant::Danger)
            .disabled(true),
    ))
    .style(style().gap(8))
}
// end example
