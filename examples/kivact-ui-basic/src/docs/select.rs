//! Catalog page of Select: sides, icons, groups, sizes, several choices and custom rows.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::style::Length;
use kivact::view::Placement;
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    let page = Page::new("select", "Select", "Components", include_str!("select.rs"))
        .description("A button that shows the chosen option and opens a list to choose from.")
        .usage("use kivact::prelude::*;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "basic",
            "Basic",
            "Pass the options and a signal of the chosen key. The list opens over the trigger, with the chosen option on the trigger's text. clearable lists the placeholder first, to choose nothing again.",
            basic_select,
        ))
        .example(
            Example::new(
                "sides",
                "Sides",
                "placement opens the list beside the trigger instead.",
                sides,
            )
            .wide(),
        )
        .example(Example::new(
            "icons",
            "With Icons",
            "with_icon gives an option an icon; icon draws one in the trigger.",
            with_icons,
        ))
        .example(Example::new(
            "groups",
            "With Groups & Labels",
            "Options given the same with_group are listed under its heading; separators draws a line between the groups.",
            with_groups,
        ))
        .example(Example::new(
            "large-list",
            "Large List",
            "A long list scrolls. Type the first letters of an option to jump to it.",
            large_list,
        ))
        .example(Example::new(
            "multiple",
            "Multiple Selection",
            "A signal of a Vec chooses several options, and the list stays open. value replaces the trigger's text.",
            multiple,
        ))
        .example(Example::new("sizes", "Sizes", "Small is 28 px high.", sizes))
        .example(Example::new(
            "plan",
            "Subscription Plan",
            "item draws the options and value the trigger with the same component.",
            subscription_plan,
        ));
    with_other_controls(page)
}

/// The examples beside other controls, in a field and in a dialog.
fn with_other_controls(page: Page) -> Page {
    page.example(Example::new(
        "button",
        "With Button",
        "A select is as high as a button of its size.",
        with_button,
    ))
    .example(Example::new(
        "item-aligned",
        "Item Aligned",
        "item_aligned asks for the list over the trigger, the default of this theme.",
        item_aligned,
    ))
    .example(Example::new(
        "field",
        "With Field",
        "A field names the select and describes it.",
        with_field,
    ))
    .example(Example::new(
        "invalid",
        "Invalid",
        "invalid on the select, or on the field around it.",
        invalid,
    ))
    .example(Example::new(
        "inline",
        "Inline with Input & NativeSelect",
        "The three controls have the same height and border.",
        inline,
    ))
    .example(Example::new(
        "disabled",
        "Disabled",
        "A disabled select cannot be opened; a disabled option is skipped.",
        disabled,
    ))
    .example(Example::new(
        "dialog",
        "In Dialog",
        "The list opens over the dialog, and Escape closes the list first.",
        in_dialog,
    ))
}

// example: basic
fn basic_select() -> impl IntoView {
    let fruits = vec![
        ListItem::new("apple", "Apple"),
        ListItem::new("banana", "Banana"),
        ListItem::new("blueberry", "Blueberry"),
        ListItem::new("grapes", "Grapes"),
        ListItem::new("pineapple", "Pineapple"),
    ];
    select(fruits, signal(None))
        .label("Fruit")
        .placeholder("Select a fruit")
        .clearable(true)
}
// end example

// example: sides
fn sides() -> impl IntoView {
    let side = |name: &'static str, placement: Placement| {
        select(berries(), signal(None))
            .label(name)
            .placeholder("Select")
            .clearable(true)
            .placement(placement)
            .style(style().width(112))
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
            .justify_content(Justify::Center)
            .gap(8),
    )
}

fn berries() -> Vec<ListItem<&'static str>> {
    vec![
        ListItem::new("apple", "Apple"),
        ListItem::new("banana", "Banana"),
        ListItem::new("blueberry", "Blueberry"),
    ]
}
// end example

// example: icons
fn with_icons() -> impl IntoView {
    let chart = |size| {
        let chosen = signal(None::<&'static str>);
        let charts = vec![
            ListItem::new("line", "Line").with_icon("chart-line"),
            ListItem::new("bar", "Bar").with_icon("chart-bar"),
            ListItem::new("pie", "Pie").with_icon("chart-pie"),
        ];
        select(charts, chosen)
            .label("Chart type")
            .placeholder("Chart Type")
            .clearable(true)
            .icon(dynamic(chosen, |chart| {
                icon(match chart {
                    Some("bar") => "chart-bar",
                    Some("pie") => "chart-pie",
                    _ => "chart-line",
                })
            }))
            .size(size)
    };
    column((chart(ControlSize::Small), chart(ControlSize::Medium))).style(style().gap(16))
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
    select(foods, signal(None))
        .label("Food")
        .placeholder("Select a fruit")
        .separators(true)
}
// end example

// example: large-list
fn large_list() -> impl IntoView {
    let items: Vec<_> = (0..100)
        .map(|index| ListItem::new(index, format!("Item {index}")))
        .collect();
    select(items, signal(None))
        .label("Item")
        .placeholder("Select an item")
        .clearable(true)
}
// end example

// example: multiple
fn multiple() -> impl IntoView {
    let fruits = vec![
        ListItem::new("Apple", "Apple"),
        ListItem::new("Banana", "Banana"),
        ListItem::new("Blueberry", "Blueberry"),
        ListItem::new("Grapes", "Grapes"),
        ListItem::new("Pineapple", "Pineapple"),
        ListItem::new("Strawberry", "Strawberry"),
        ListItem::new("Watermelon", "Watermelon"),
    ];
    let chosen = signal(Vec::<&'static str>::new());
    select(fruits, chosen)
        .label("Fruits")
        .value(text(move || {
            chosen.with(|fruits| match fruits.as_slice() {
                [] => "Select fruits".to_owned(),
                [fruit] => (*fruit).to_owned(),
                _ => format!("{} fruits selected", fruits.len()),
            })
        }))
        .style(style().width(288))
}
// end example

// example: sizes
fn sizes() -> impl IntoView {
    let fruit = |size| {
        select(berries(), signal(None))
            .label("Fruit")
            .placeholder("Select a fruit")
            .clearable(true)
            .size(size)
    };
    column((fruit(ControlSize::Small), fruit(ControlSize::Medium))).style(style().gap(16))
}
// end example

// example: plan
#[derive(Clone, Copy)]
struct Plan {
    name: &'static str,
    description: &'static str,
}

const PLANS: [Plan; 3] = [
    Plan {
        name: "Starter",
        description: "Perfect for individuals getting started.",
    },
    Plan {
        name: "Professional",
        description: "Ideal for growing teams and businesses.",
    },
    Plan {
        name: "Enterprise",
        description: "Advanced features for large organizations.",
    },
];

fn subscription_plan() -> impl IntoView {
    let chosen = signal(Some(0));
    let plans: Vec<_> = PLANS
        .iter()
        .enumerate()
        .map(|(index, plan)| ListItem::new(index, plan.name))
        .collect();
    select(plans, chosen)
        .label("Plan")
        .value(dynamic(chosen, |plan| plan.map(plan_item)))
        .item(|item, _| plan_item(item.with(|item| *item.key())))
        .style(style().width(288).height(Length::Auto))
}

fn plan_item(index: usize) -> impl IntoView {
    let plan = PLANS[index];
    kivact::ui::item_row(plan.name)
        .description(plan.description)
        .variant(basic::ItemSize::Xs)
        .style(style().padding(0))
}
// end example

// example: button
fn with_button() -> impl IntoView {
    let line = |size| {
        row((
            select(berries(), signal(None))
                .label("Fruit")
                .placeholder("Select a fruit")
                .clearable(true)
                .size(size),
            button("Submit").variant(ButtonVariant::Outline).size(size),
        ))
        .style(style().align_items(Align::Center).gap(8))
    };
    column((line(ControlSize::Small), line(ControlSize::Medium))).style(style().gap(16))
}
// end example

// example: item-aligned
fn item_aligned() -> impl IntoView {
    let fruits = vec![
        ListItem::new("apple", "Apple"),
        ListItem::new("banana", "Banana"),
        ListItem::new("blueberry", "Blueberry"),
        ListItem::new("grapes", "Grapes").disabled(true),
        ListItem::new("pineapple", "Pineapple"),
    ];
    select(fruits, signal(None))
        .label("Fruit")
        .placeholder("Select a fruit")
        .clearable(true)
        .item_aligned(true)
}
// end example

// example: field
fn with_field() -> impl IntoView {
    field(
        "Favorite Fruit",
        select(fruits(), signal(None))
            .placeholder("Select a fruit")
            .clearable(true),
    )
    .hint("Choose your favorite fruit from the list.")
}

fn fruits() -> Vec<ListItem<&'static str>> {
    vec![
        ListItem::new("apple", "Apple"),
        ListItem::new("banana", "Banana"),
        ListItem::new("blueberry", "Blueberry"),
        ListItem::new("grapes", "Grapes"),
        ListItem::new("pineapple", "Pineapple"),
    ]
}
// end example

// example: invalid
fn invalid() -> impl IntoView {
    column((
        select(fruits(), signal(None))
            .label("Fruit")
            .placeholder("Select a fruit")
            .clearable(true)
            .invalid(true),
        field(
            "Favorite Fruit",
            select(fruits(), signal(None))
                .placeholder("Select a fruit")
                .clearable(true),
        )
        .error(Some("Please select a valid fruit.".to_owned())),
    ))
    .style(style().width(pct(100)).align_items(Align::Start).gap(16))
}
// end example

// example: inline
fn inline() -> impl IntoView {
    let filters = vec![
        ListItem::new("all", "All"),
        ListItem::new("active", "Active"),
        ListItem::new("inactive", "Inactive"),
    ];
    let orders = vec![
        ListItem::new("name", "Name"),
        ListItem::new("date", "Date"),
        ListItem::new("status", "Status"),
    ];
    row((
        text_input(signal(String::new()))
            .label("Search")
            .placeholder("Search...")
            .style(style().flex_grow(1).flex_basis(0)),
        select(filters, signal(None))
            .label("Filter")
            .placeholder("Filter")
            .clearable(true)
            .style(style().width(140)),
        basic::native_select(orders, signal(None))
            .label("Sort by")
            .placeholder("Sort by")
            .clearable(true)
            .style(style().width(140)),
    ))
    .style(style().width(pct(100)).align_items(Align::Center).gap(8))
}
// end example

// example: disabled
fn disabled() -> impl IntoView {
    select(fruits(), signal(None))
        .label("Fruit")
        .placeholder("Select a fruit")
        .clearable(true)
        .disabled(true)
}
// end example

// example: dialog
fn in_dialog() -> impl IntoView {
    dialog("Select Example", signal(false))
        .description("Use the select below to choose a fruit.")
        .content(|| {
            row(select(fruits(), signal(None))
                .label("Fruit")
                .placeholder("Select a fruit")
                .clearable(true))
        })
        .attach(button("Open Dialog").variant(ButtonVariant::Outline))
}
// end example
