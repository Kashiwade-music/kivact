//! The table of the dashboard block: the document's sections, with a drawer for each.

use super::dashboard_data::{SECTIONS, Section};
use kivact::geometry::Edge;
use kivact::prelude::*;
use kivact::style::BorderStyle;
use kivact::ui::{DataColumn, DialogKind, badge, data_table, dialog_close};
use kivact_ui_basic as basic;

const COLUMNS: [&str; 6] = [
    "Header",
    "Section Type",
    "Status",
    "Target",
    "Limit",
    "Reviewer",
];

/// The tabs, the table's controls beside them, and the chosen panel.
pub(crate) fn sections_panel() -> impl IntoView {
    let shown = signal("outline");
    column((
        controls(shown),
        dynamic(shown, |view| match view {
            "outline" => outline().into_view(),
            _ => empty_panel().into_view(),
        }),
    ))
    .style(style().gap(24).padding_x(24))
}

fn controls(shown: Signal<&'static str>) -> impl IntoView {
    let views = vec![
        ListItem::new("outline", "Outline"),
        ListItem::new("past", "Past Performance"),
        ListItem::new("people", "Key Personnel"),
        ListItem::new("focus", "Focus Documents"),
    ];
    let add = button("Add Section")
        .icon(icon("plus"))
        .variant(ButtonVariant::Outline)
        .size(ControlSize::Small);
    row((tabs("View", views, shown), add)).style(
        style()
            .align_items(Align::Center)
            .justify_content(Justify::SpaceBetween),
    )
}

/// A view that has nothing yet.
fn empty_panel() -> impl IntoView {
    node().style(
        style()
            .aspect_ratio(16.0 / 9.0)
            .border(1, basic::BORDER)
            .border_style(BorderStyle::Dashed)
            .border_radius(10),
    )
}

fn outline() -> impl IntoView {
    let rows = signal(SECTIONS.to_vec());
    let size = signal(10_usize);
    data_table(rows, |section: &Section| section.id, columns())
        .row_label(|section: &Section| section.header.to_owned())
        .selection(signal(Vec::new()))
        .on_reorder(move |change| {
            rows.update(|rows| {
                if let Some(from) = rows.iter().position(|row| row.id == change.key) {
                    let row = rows.remove(from);
                    rows.insert(change.to.min(rows.len()), row);
                }
            });
        })
        .page(signal(0), size)
        .page_sizes(size, vec![10, 20, 30, 40, 50])
        .row_actions(48.0, |_| row_menu())
}

fn columns() -> Vec<DataColumn<Section>> {
    let title = |at: usize| COLUMNS[at];
    let outlined = |label: &'static str| {
        badge(label)
            .variant(basic::BadgeVariant::Outline)
            .style(style().padding_x(6).color(basic::MUTED_FOREGROUND))
    };
    let status = |section: &Section| if section.done { "Done" } else { "In Process" };
    vec![
        DataColumn::new(title(0), |s: &Section| s.header.to_owned())
            .cell(|s: &Section| section_drawer(*s))
            .width(260.0),
        DataColumn::new(title(1), |s: &Section| s.kind.to_owned())
            .cell(move |s: &Section| outlined(s.kind))
            .width(170.0),
        DataColumn::new(title(2), move |s: &Section| status(s).to_owned())
            .cell(move |s: &Section| {
                let glyph = if s.done { "circle-check" } else { "loader" };
                outlined(status(s)).icon(icon(glyph))
            })
            .width(120.0),
        DataColumn::new(title(3), |s: &Section| s.target.to_string())
            .cell(|s: &Section| number_field("Target", s.target))
            .numeric(true)
            .width(90.0),
        DataColumn::new(title(4), |s: &Section| s.limit.to_string())
            .cell(|s: &Section| number_field("Limit", s.limit))
            .numeric(true)
            .width(90.0),
        DataColumn::new(title(5), |s: &Section| {
            s.reviewer.unwrap_or_default().to_owned()
        })
        .cell(|s: &Section| match s.reviewer {
            Some(name) => text(name).into_view(),
            None => reviewer_select(signal(None)).into_view(),
        })
        .width(170.0),
    ]
}

/// A number to edit in its cell; its frame shows with the pointer and the focus.
fn number_field(label: &'static str, value: u32) -> impl IntoView {
    text_input(signal(value.to_string())).label(label).style(
        style()
            .width(64)
            .text_align(TextAlign::End)
            .border(1, Color::TRANSPARENT)
            .background(Color::TRANSPARENT)
            .hover(style().background(basic::INPUT.with_alpha(0.3)))
            .focus_visible(style().border(1, basic::RING).background(basic::BACKGROUND)),
    )
}

fn reviewer_select(reviewer: Signal<Option<&'static str>>) -> impl Element {
    let names = ["Eddie Lake", "Jamik Tashpulatov", "Emily Whalen"];
    select(
        names.map(|name| ListItem::new(name, name)).to_vec(),
        reviewer,
    )
    .label("Reviewer")
    .placeholder("Assign reviewer")
    .size(ControlSize::Small)
}

fn row_menu() -> impl IntoView {
    menu(
        "Actions",
        vec![
            MenuEntry::item("edit", "Edit"),
            MenuEntry::item("copy", "Make a copy"),
            MenuEntry::item("favorite", "Favorite"),
            MenuEntry::separator(),
            MenuEntry::item("delete", "Delete").destructive(true),
        ],
    )
    .attach(
        button("Open menu")
            .hide_label(true)
            .icon(icon("ellipsis-vertical"))
            .variant(ButtonVariant::Ghost),
    )
}

/// The section's name; a press opens its form in a drawer.
fn section_drawer(section: Section) -> impl IntoView {
    dialog(section.header, signal(false))
        .kind(DialogKind::Drawer(Edge::Right))
        .description("Showing total visitors for the last 6 months")
        .content(move || section_form(section))
        .footer(|| {
            (
                dialog_close("Submit").variant(ButtonVariant::Primary),
                dialog_close("Done"),
            )
        })
        .attach(
            button(section.header)
                .variant(ButtonVariant::Link)
                .style(style().padding_x(0).color(basic::FOREGROUND)),
        )
}

fn section_form(section: Section) -> impl IntoView {
    let field_of = |label, value: String| field(label, text_input(signal(value)));
    let half = || style().flex_grow(1).flex_basis(0).min_width(0);
    let numbers = row((
        field_of("Target", section.target.to_string()).style(half()),
        field_of("Limit", section.limit.to_string()).style(half()),
    ));
    let trend = row((
        text("Trending up by 5.2% this month"),
        icon("trending-up").style(style().size(16, 16)),
    ));
    column((
        visitors_chart(),
        basic::separator(),
        trend.style(style().gap(8).font_weight(500)),
        basic::muted("Showing total visitors for the last 6 months. This is just some random text to test the layout. It spans multiple lines and should wrap around."),
        basic::separator(),
        field_of("Header", section.header.to_owned()),
        field_of("Type", section.kind.to_owned()),
        numbers.style(style().gap(16)),
        field("Reviewer", reviewer_select(signal(section.reviewer))),
    ))
    .style(style().gap(16))
}

fn visitors_chart() -> impl IntoView {
    let series = vec![
        basic::ChartSeries::new("Mobile")
            .color(basic::PRIMARY)
            .fill_opacity(0.6),
        basic::ChartSeries::new("Desktop")
            .color(basic::PRIMARY)
            .fill_opacity(0.4),
    ];
    let months = [
        ("Jan", [80.0, 186.0]),
        ("Feb", [200.0, 305.0]),
        ("Mar", [120.0, 237.0]),
        ("Apr", [190.0, 73.0]),
        ("May", [130.0, 209.0]),
        ("Jun", [140.0, 214.0]),
    ];
    let rows = months.map(|(name, values)| basic::ChartRow::new(name, values));
    basic::chart(series, rows.to_vec())
        .kind(basic::ChartKind::Area)
        .stacked(true)
        .curve(basic::ChartCurve::Natural)
        .category_axis(false)
        .style(style().width(pct(100)).height(200))
}
