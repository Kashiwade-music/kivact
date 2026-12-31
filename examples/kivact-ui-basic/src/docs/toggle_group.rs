//! Catalog page of Toggle Group: looks, sizes, spacing, icons, vertical and a font picker.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::style::FlexDirection;
use kivact::ui::toggle_group;
use kivact::view::{InputPurpose, Orientation};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    with_controls(Page::new("toggle-group", "Toggle Group", "Components", include_str!("toggle_group.rs"))
        .description("Related toggles of which one or several are pressed. The type of the signal decides: an Option holds one key, a Vec holds many.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::toggle_group;\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "basic",
            "Basic",
            "A Vec signal lets several be pressed. icon_only shows only the icons; the labels stay as names. The arrow keys move the focus, and Space presses.",
            basic,
        ))
        .example(Example::new(
            "outline",
            "Outline",
            "An Option signal lets at most one be pressed. The items stand 8 px apart.",
            outline,
        ))
        .example(Example::new(
            "outline-icons",
            "Outline With Icons",
            "Outlined items with icons only.",
            outline_with_icons,
        ))
        .example(Example::new(
            "sizes",
            "Sizes",
            "size is the size of every item.",
            sizes,
        ))
        .example(Example::new(
            "spacing",
            "With Spacing",
            "spacing is the gap in steps of 4 px; the default is 2.",
            with_spacing,
        ))
        .example(Example::new(
            "icons",
            "With Icons",
            "with_icon puts an icon before the label of an item.",
            with_icons,
        ))
        .example(Example::new(
            "filter",
            "Filter",
            "One of several filters.",
            filter,
        ))
        .example(Example::new(
            "date-range",
            "Date Range",
            "Which range of dates to show.",
            date_range,
        )))
}

/// The examples beside other controls and with content of their own.
fn with_controls(page: Page) -> Page {
    page.example(Example::new(
        "sort",
        "Sort",
        "Items with an icon and a label.",
        sort,
    ))
    .example(Example::new(
        "input-select",
        "With Input and Select",
        "A group is as high as an input and a select.",
        with_input_and_select,
    ))
    .example(Example::new(
        "vertical",
        "Vertical",
        "Orientation::Vertical stacks the items.",
        vertical,
    ))
    .example(Example::new(
        "vertical-outline",
        "Vertical Outline",
        "Outlined items in a column.",
        vertical_outline,
    ))
    .example(Example::new(
        "vertical-outline-icons",
        "Vertical Outline With Icons",
        "A column of icons.",
        vertical_outline_with_icons,
    ))
    .example(Example::new(
        "vertical-spacing",
        "Vertical With Spacing",
        "spacing works in a column too.",
        vertical_with_spacing,
    ))
    .example(Example::new(
        "font-weight",
        "Font Weight Selector",
        "item replaces the content of each item, and item_node adds modifiers to its button.",
        font_weight_selector,
    ))
    .example(Example::new(
        "joined",
        "Joined",
        "spacing(0.0) joins the items: outlined ones share the line between them.",
        joined,
    ))
}

// example: basic
fn basic() -> impl IntoView {
    let styles = vec![
        ListItem::new("bold", "Bold").with_icon("bold"),
        ListItem::new("italic", "Italic").with_icon("italic"),
        ListItem::new("underline", "Underline").with_icon("underline"),
    ];
    toggle_group("Text style", styles, signal(Vec::new()))
        .icon_only(true)
        .gap(4.0)
}
// end example

// example: outline
fn outline() -> impl IntoView {
    let calls = vec![
        ListItem::new("all", "All"),
        ListItem::new("missed", "Missed"),
    ];
    toggle_group("Calls", calls, signal(Some("all"))).variant(basic::ToggleVariant::Outline)
}
// end example

// example: outline-icons
fn outline_with_icons() -> impl IntoView {
    let styles = vec![
        ListItem::new("bold", "Bold").with_icon("bold"),
        ListItem::new("italic", "Italic").with_icon("italic"),
        ListItem::new("underline", "Underline").with_icon("underline"),
    ];
    toggle_group("Text style", styles, signal(Vec::new()))
        .variant(basic::ToggleVariant::Outline)
        .size(ControlSize::Small)
        .icon_only(true)
}
// end example

// example: sizes
fn sizes() -> impl IntoView {
    let sides = |size| {
        let sides = vec![
            ListItem::new("top", "Top"),
            ListItem::new("bottom", "Bottom"),
            ListItem::new("left", "Left"),
            ListItem::new("right", "Right"),
        ];
        toggle_group("Side", sides, signal(Some("top")))
            .variant(basic::ToggleVariant::Outline)
            .size(size)
    };
    column((sides(ControlSize::Small), sides(ControlSize::Medium))).style(style().gap(16))
}
// end example

// example: spacing
fn with_spacing() -> impl IntoView {
    let sides = vec![
        ListItem::new("top", "Top"),
        ListItem::new("bottom", "Bottom"),
        ListItem::new("left", "Left"),
        ListItem::new("right", "Right"),
    ];
    toggle_group("Side", sides, signal(Some("top")))
        .size(ControlSize::Small)
        .gap(8.0)
}
// end example

// example: icons
fn with_icons() -> impl IntoView {
    let marks = vec![
        ListItem::new("star", "Star").with_icon("star"),
        ListItem::new("heart", "Heart").with_icon("heart"),
        ListItem::new("bookmark", "Bookmark").with_icon("bookmark"),
    ];
    toggle_group("Marks", marks, signal(Vec::new()))
        .variant(basic::ToggleVariant::Outline)
        .size(ControlSize::Small)
        .gap(8.0)
}
// end example

// example: filter
fn filter() -> impl IntoView {
    let states = vec![
        ListItem::new("all", "All"),
        ListItem::new("active", "Active"),
        ListItem::new("completed", "Completed"),
        ListItem::new("archived", "Archived"),
    ];
    toggle_group("Filter", states, signal(Some("all")))
        .variant(basic::ToggleVariant::Outline)
        .size(ControlSize::Small)
}
// end example

// example: date-range
fn date_range() -> impl IntoView {
    let ranges = vec![
        ListItem::new("today", "Today"),
        ListItem::new("week", "This Week"),
        ListItem::new("month", "This Month"),
        ListItem::new("year", "This Year"),
    ];
    toggle_group("Date range", ranges, signal(Some("today")))
        .variant(basic::ToggleVariant::Outline)
        .size(ControlSize::Small)
        .gap(8.0)
}
// end example

// example: sort
fn sort() -> impl IntoView {
    let orders = vec![
        ListItem::new("newest", "Newest").with_icon("arrow-down"),
        ListItem::new("oldest", "Oldest").with_icon("arrow-up"),
        ListItem::new("popular", "Popular").with_icon("trending-up"),
    ];
    toggle_group("Sort", orders, signal(Some("newest")))
        .variant(basic::ToggleVariant::Outline)
        .size(ControlSize::Small)
}
// end example

// example: input-select
fn with_input_and_select() -> impl IntoView {
    let states = vec![
        ListItem::new("all", "All"),
        ListItem::new("active", "Active"),
        ListItem::new("archived", "Archived"),
    ];
    let views = vec![ListItem::new("grid", "Grid"), ListItem::new("list", "List")];
    row((
        text_input(signal(String::new()))
            .label("Search")
            .purpose(InputPurpose::Search)
            .placeholder("Search...")
            .style(style().flex_grow(1).flex_basis(0)),
        select(states, signal(Some("all")))
            .label("State")
            .style(style().width(128)),
        toggle_group("View", views, signal(Some("grid"))).variant(basic::ToggleVariant::Outline),
    ))
    .style(style().width(pct(100)).gap(8).align_items(Align::Center))
}
// end example

// example: vertical
fn vertical() -> impl IntoView {
    let styles = vec![
        ListItem::new("bold", "Bold").with_icon("bold"),
        ListItem::new("italic", "Italic").with_icon("italic"),
        ListItem::new("underline", "Underline").with_icon("underline"),
    ];
    toggle_group("Text style", styles, signal(Vec::new()))
        .orientation(Orientation::Vertical)
        .icon_only(true)
        .gap(4.0)
}
// end example

// example: vertical-outline
fn vertical_outline() -> impl IntoView {
    let states = vec![
        ListItem::new("all", "All"),
        ListItem::new("active", "Active"),
        ListItem::new("completed", "Completed"),
        ListItem::new("archived", "Archived"),
    ];
    toggle_group("Filter", states, signal(Some("all")))
        .variant(basic::ToggleVariant::Outline)
        .orientation(Orientation::Vertical)
        .size(ControlSize::Small)
}
// end example

// example: vertical-outline-icons
fn vertical_outline_with_icons() -> impl IntoView {
    let styles = vec![
        ListItem::new("bold", "Bold").with_icon("bold"),
        ListItem::new("italic", "Italic").with_icon("italic"),
        ListItem::new("underline", "Underline").with_icon("underline"),
    ];
    toggle_group("Text style", styles, signal(Vec::new()))
        .variant(basic::ToggleVariant::Outline)
        .orientation(Orientation::Vertical)
        .size(ControlSize::Small)
        .icon_only(true)
}
// end example

// example: vertical-spacing
fn vertical_with_spacing() -> impl IntoView {
    let sides = vec![
        ListItem::new("top", "Top"),
        ListItem::new("bottom", "Bottom"),
        ListItem::new("left", "Left"),
        ListItem::new("right", "Right"),
    ];
    toggle_group("Side", sides, signal(Some("top")))
        .orientation(Orientation::Vertical)
        .size(ControlSize::Small)
        .gap(4.0)
}
// end example

// example: font-weight
fn font_weight_selector() -> impl IntoView {
    let weights = vec![
        ListItem::new(300, "Light"),
        ListItem::new(400, "Normal"),
        ListItem::new(500, "Medium"),
        ListItem::new(700, "Bold"),
    ];
    let weight = signal(Some(400));
    let name = move || match weight.get() {
        Some(300) => "font-light",
        Some(500) => "font-medium",
        Some(700) => "font-bold",
        _ => "font-normal",
    };
    field(
        "Font Weight",
        toggle_group("Font Weight", weights, weight)
            .variant(basic::ToggleVariant::Outline)
            .size(ControlSize::Large)
            .gap(8.0)
            .item(|item, _| {
                (
                    text("Aa").style(move || {
                        style()
                            .font_size(24)
                            .line_height(1.0)
                            .font_weight(*item.get().key())
                    }),
                    text(move || item.get().label().to_string())
                        .style(style().color(basic::MUTED_FOREGROUND)),
                )
                    .into_view()
            })
            .item_node(|node, _, _| {
                node.style(
                    style()
                        .size(64, 64)
                        .flex_direction(FlexDirection::Column)
                        .border_radius(14),
                )
            }),
    )
    .hint(
        row((
            "Use",
            basic::inline_code(name).style(
                style()
                    .padding_x(4)
                    .padding_y(2)
                    .border_radius(6)
                    .color(basic::MUTED_FOREGROUND)
                    .font_size(12)
                    .font_weight(400),
            ),
            "to set the font weight.",
        ))
        .style(style().align_items(Align::Center).gap(4)),
    )
}
// end example

// example: joined
fn joined() -> impl IntoView {
    let sides = vec![
        ListItem::new("left", "Left"),
        ListItem::new("center", "Center"),
        ListItem::new("right", "Right"),
    ];
    toggle_group("Alignment", sides, signal(Some("left")))
        .variant(basic::ToggleVariant::Outline)
        .gap(0.0)
}
// end example
