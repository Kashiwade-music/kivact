//! Catalog page of Native Select: groups, sizes, a field, disabled and invalid.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("native-select", "Native Select", "Components", include_str!("native_select.rs"))
        .description("A select drawn like the browser's own, as wide as its widest option.")
        .usage("use kivact::prelude::*;\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "basic",
            "Basic",
            "native_select takes the props of select. The arrow keys choose without opening; a press opens the list.",
            basic,
        ))
        .example(Example::new(
            "groups",
            "With Groups",
            "Options given the same with_group are listed under its heading.",
            with_groups,
        ))
        .example(Example::new("sizes", "Sizes", "Small is 28 px high.", sizes))
        .example(Example::new(
            "field",
            "With Field",
            "In a field it takes the field's width.",
            with_field,
        ))
        .example(Example::new(
            "disabled",
            "Disabled",
            "A disabled select is drawn faint and cannot be opened.",
            disabled,
        ))
        .example(Example::new(
            "invalid",
            "Invalid",
            "invalid draws the border and the ring in the destructive color.",
            invalid,
        ))
}

// example: basic
fn basic() -> impl IntoView {
    let fruits = vec![
        ListItem::new("apple", "Apple"),
        ListItem::new("banana", "Banana"),
        ListItem::new("blueberry", "Blueberry"),
        ListItem::new("grapes", "Grapes").disabled(true),
        ListItem::new("pineapple", "Pineapple"),
    ];
    basic::native_select(fruits, signal(None))
        .label("Fruit")
        .placeholder("Select a fruit")
        .clearable(true)
}
// end example

// example: groups
fn with_groups() -> impl IntoView {
    let foods = vec![
        ListItem::new("apple", "Apple").with_group("Fruits"),
        ListItem::new("banana", "Banana").with_group("Fruits"),
        ListItem::new("blueberry", "Blueberry").with_group("Fruits"),
        ListItem::new("carrot", "Carrot").with_group("Vegetables"),
        ListItem::new("broccoli", "Broccoli").with_group("Vegetables"),
        ListItem::new("spinach", "Spinach").with_group("Vegetables"),
    ];
    basic::native_select(foods, signal(None))
        .label("Food")
        .placeholder("Select a food")
        .clearable(true)
}
// end example

// example: sizes
fn sizes() -> impl IntoView {
    let fruit = |size| {
        basic::native_select(fruits(), signal(None))
            .label("Fruit")
            .placeholder("Select a fruit")
            .clearable(true)
            .size(size)
    };
    column((fruit(ControlSize::Small), fruit(ControlSize::Medium)))
        .style(style().align_items(Align::Start).gap(16))
}

fn fruits() -> Vec<ListItem<&'static str>> {
    vec![
        ListItem::new("apple", "Apple"),
        ListItem::new("banana", "Banana"),
        ListItem::new("blueberry", "Blueberry"),
    ]
}
// end example

// example: field
fn with_field() -> impl IntoView {
    let countries = vec![
        ListItem::new("us", "United States"),
        ListItem::new("uk", "United Kingdom"),
        ListItem::new("ca", "Canada"),
        ListItem::new("au", "Australia"),
    ];
    field(
        "Country",
        basic::native_select(countries, signal(None)).placeholder("Select a country"),
    )
    .hint("Select your country of residence.")
}
// end example

// example: disabled
fn disabled() -> impl IntoView {
    basic::native_select(fruits(), signal(None))
        .label("Fruit")
        .placeholder("Disabled")
        .clearable(true)
        .disabled(true)
}
// end example

// example: invalid
fn invalid() -> impl IntoView {
    basic::native_select(fruits(), signal(None))
        .label("Fruit")
        .placeholder("Error state")
        .clearable(true)
        .invalid(true)
}
// end example
