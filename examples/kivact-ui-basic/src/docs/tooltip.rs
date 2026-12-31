//! Catalog page of Tooltip: sides, icons, long and formatted content, a disabled button and keys.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::{LinkUnderline, link};
use kivact::view::Placement;
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("tooltip", "Tooltip", "Components", include_str!("tooltip.rs"))
        .description("A short label at a control while the pointer is on it or it has the focus.")
        .usage("use kivact::prelude::*;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "basic",
            "Basic",
            "tooltip takes the label and the control. The label also describes the control to assistive technology.",
            basic_tooltip,
        ))
        .example(Example::new(
            "sides",
            "Sides",
            "placement chooses the side of the control.",
            sides,
        ))
        .example(Example::new(
            "icon",
            "With Icon",
            "A button that shows only an icon says what it does in a tooltip.",
            with_icon,
        ))
        .example(Example::new(
            "long",
            "Long Content",
            "A long label breaks its lines at 320 px.",
            long_content,
        ))
        .example(Example::new(
            "disabled",
            "Disabled",
            "A disabled button still shows its tooltip, which can say why.",
            disabled,
        ))
        .example(Example::new(
            "keys",
            "With Keyboard Shortcut",
            "shortcut shows the keys after the label.",
            with_shortcut,
        ))
        .example(Example::new(
            "link",
            "On Link",
            "Any element can have a tooltip.",
            on_link,
        ))
        .example(Example::new(
            "formatted",
            "Formatted Content",
            "content shows a view instead of the label.",
            formatted,
        ))
}

/// `view` at the start of the preview, as wide as it is.
fn at_start(view: impl IntoView) -> impl IntoView {
    row(view)
}

// example: basic
fn basic_tooltip() -> impl IntoView {
    at_start(tooltip(
        "Add to library",
        button("Show Tooltip").variant(ButtonVariant::Outline),
    ))
}
// end example

// example: sides
fn sides() -> impl IntoView {
    let side = |name: &'static str, placement: Placement| {
        tooltip(
            "Add to library",
            button(name).variant(ButtonVariant::Outline),
        )
        .placement(placement)
    };
    row((
        side("Inline Start", Placement::Start),
        side("Left", Placement::Start),
        side("Top", Placement::Above),
        side("Bottom", Placement::Below),
        side("Right", Placement::End),
        side("Inline End", Placement::End),
    ))
    .style(style().flex_wrap(true).gap(8))
}
// end example

// example: icon
fn with_icon() -> impl IntoView {
    at_start(tooltip(
        "Additional information",
        button("Info")
            .variant(ButtonVariant::Ghost)
            .icon(icon("info"))
            .hide_label(true),
    ))
}
// end example

// example: long
fn long_content() -> impl IntoView {
    at_start(tooltip(
        "To learn more about how this works, check out the docs. If you have any questions, please reach out to us.",
        button("Show Tooltip").variant(ButtonVariant::Outline),
    ))
}
// end example

// example: disabled
fn disabled() -> impl IntoView {
    at_start(tooltip(
        "This feature is currently unavailable",
        button("Disabled")
            .variant(ButtonVariant::Outline)
            .disabled(true),
    ))
}
// end example

// example: keys
fn with_shortcut() -> impl IntoView {
    let save = button("Save")
        .variant(ButtonVariant::Outline)
        .size(ControlSize::Small)
        .icon(icon("save"))
        .hide_label(true);
    at_start(tooltip("Save Changes", save).shortcut("S"))
}
// end example

// example: link
fn on_link() -> impl IntoView {
    let learn_more = link("Learn more")
        .underline(LinkUnderline::Hover)
        .on_press(|| {})
        .style(
            style()
                .font_size(14)
                .line_height(20.0 / 14.0)
                .color(basic::PRIMARY),
        );
    at_start(tooltip("Click to read the documentation", learn_more))
}
// end example

// example: formatted
fn formatted() -> impl IntoView {
    let status = tooltip(
        "Active, last updated 2 hours ago",
        button("Status").variant(ButtonVariant::Outline),
    )
    .content(|| {
        column((
            text("Active").style(style().font_weight(600)),
            text("Last updated 2 hours ago").style(style().opacity(0.8)),
        ))
        .style(style().gap(4))
    });
    at_start(status)
}
// end example
