//! Catalog page of Radio Group: options, cards, a field set, a grid, disabled and invalid.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::style::{Display, Track};
use kivact::ui::{ControlSide, RadioGroupVariant};
use kivact::view::Orientation;
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("radio-group", "Radio Group", "Components", include_str!("radio_group.rs"))
        .description("Chooses one of several options. It is the standard radio_group in the Lyra look.")
        .usage("use kivact::prelude::*;\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "basic",
            "Basic",
            "Pass a label, the options and a signal. The arrow keys move the focus and select; disabled options are skipped.",
            basic,
        ))
        .example(Example::new(
            "descriptions",
            "With Descriptions",
            "RadioGroupVariant::Card puts each option in a pressable frame, and control_side moves the circle to its end. item replaces what an option shows beside the circle.",
            descriptions,
        ))
        .example(Example::new(
            "field-set",
            "With FieldSet",
            "basic::field_set gives the group a legend and a description. choices(true) uses the smaller gap of a list of choices.",
            in_field_set,
        ))
        .example(Example::new(
            "grid",
            "Grid Layout",
            "The style of the group lays out its options.",
            grid_layout,
        ))
        .example(Example::new(
            "disabled",
            "Disabled",
            "A disabled group makes all of its options faint.",
            disabled,
        ))
        .example(Example::new(
            "invalid",
            "Invalid",
            "invalid colors the circles and the labels of the options.",
            invalid,
        ))
        .example(Example::new(
            "horizontal",
            "Horizontal",
            "Orientation::Horizontal puts the options side by side.",
            horizontal,
        ))
}

// example: basic
fn basic() -> impl IntoView {
    let options = vec![
        ListItem::new("default", "Default"),
        ListItem::new("comfortable", "Comfortable"),
        ListItem::new("compact", "Compact"),
    ];
    radio_group("Density", options, signal(Some("comfortable")))
}
// end example

// example: descriptions
fn descriptions() -> impl IntoView {
    let plans = vec![
        ListItem::new("plus", "Plus").with_description("For individuals and small teams"),
        ListItem::new("pro", "Pro").with_description("For growing businesses"),
        ListItem::new("enterprise", "Enterprise")
            .with_description("For large teams and enterprises"),
    ];
    radio_group("Plan", plans, signal(Some("plus")))
        .variant(RadioGroupVariant::Card)
        .control_side(ControlSide::End)
        .item(|plan, _| {
            column((
                text(move || plan.get().label().to_string()).style(style().font_weight(500)),
                text(move || plan.get().description().unwrap_or_default().to_string())
                    .style(style().line_height(1.5).color(basic::MUTED_FOREGROUND)),
            ))
            .style(style().gap(2).line_height(1.375))
            .into_view()
        })
}
// end example

// example: field-set
fn in_field_set() -> impl IntoView {
    let levels = vec![
        ListItem::new("high", "High"),
        ListItem::new("medium", "Medium"),
        ListItem::new("low", "Low"),
    ];
    let levels = radio_group("Battery Level", levels, signal(Some("medium")));
    basic::field_set(basic::choice_group(levels))
        .legend("Battery Level")
        .description("Choose your preferred battery level.")
}
// end example

// example: grid
fn grid_layout() -> impl IntoView {
    let sizes = vec![
        ListItem::new("small", "Small"),
        ListItem::new("medium", "Medium"),
        ListItem::new("large", "Large"),
        ListItem::new("xlarge", "X-Large"),
    ];
    radio_group("Size", sizes, signal(Some("medium")))
        .variant(RadioGroupVariant::Card)
        .item(|size, _| {
            text(move || size.get().label().to_string())
                .style(style().font_weight(500).line_height(1.375))
                .into_view()
        })
        .style(
            style()
                .display(Display::Grid)
                .grid_template_columns(vec![Track::fr(1), Track::fr(1)])
                .gap(8),
        )
}
// end example

// example: disabled
fn disabled() -> impl IntoView {
    let options = vec![
        ListItem::new(1, "Option 1"),
        ListItem::new(2, "Option 2"),
        ListItem::new(3, "Option 3"),
    ];
    radio_group("Options", options, signal(Some(2))).disabled(true)
}
// end example

// example: invalid
fn invalid() -> impl IntoView {
    let channels = vec![
        ListItem::new("email", "Email only"),
        ListItem::new("sms", "SMS only"),
        ListItem::new("both", "Both Email & SMS"),
    ];
    let channels =
        radio_group("Notification Preferences", channels, signal(Some("email"))).invalid(true);
    basic::field_set(basic::choice_group(channels))
        .legend("Notification Preferences")
        .description("Choose how you want to receive notifications.")
}
// end example

// example: horizontal
fn horizontal() -> impl IntoView {
    let options = vec![
        ListItem::new("default", "Default"),
        ListItem::new("comfortable", "Comfortable"),
        ListItem::new("compact", "Compact"),
    ];
    radio_group("Density", options, signal(None)).orientation(Orientation::Horizontal)
}
// end example
