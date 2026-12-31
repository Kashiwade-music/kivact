//! Catalog page of Chart: area, bar, line, pie, radial and radar.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::geometry::Edges;
use kivact::prelude::*;
use kivact::view::Orientation;
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("chart", "Chart", "Components", include_str!("chart.rs"))
        .description("Draws bars, lines, areas, pies, radars and rings from a list of series and rows of values. The tooltip shows the values under the pointer or of the row chosen with the arrow keys.")
        .usage("use kivact::prelude::*;\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "area",
            "Area Chart",
            "ChartKind::Area with a natural curve. category_format shortens the labels of the axis; the tooltip keeps the whole name.",
            area,
        ))
        .example(Example::new(
            "bar",
            "Bar Chart",
            "The default kind is Bar. A series without a color takes the next of the theme's five chart colors.",
            bar,
        ))
        .example(Example::new(
            "line",
            "Line Chart",
            "ChartKind::Line with a monotone curve, which never leaves the range of its points.",
            line,
        ))
        .example(Example::new(
            "pie",
            "Pie Chart",
            "Each series is a slice. inner_radius makes a ring of the pie, and center is a view in its middle, such as a chart_total.",
            pie,
        ))
        .example(Example::new(
            "radial",
            "Radial Chart",
            "Each series is a ring; the largest one reaches end_angle. track_width draws the track as a thin full circle.",
            radial,
        ))
        .example(Example::new(
            "radar",
            "Radar Chart",
            "Each row is an axis of the web and each series a polygon. fill_opacity sets how opaque a polygon is.",
            radar,
        ))
        .example(Example::new(
            "stacked",
            "Stacked and Horizontal",
            "stacked(true) puts the bars of a row on top of each other, and Orientation::Horizontal lays them out sideways. An icon of a series replaces its mark in the legend and the tooltip.",
            stacked,
        ))
        .example(Example::new(
            "live",
            "Live Data",
            "The rows and most options take a signal. A series can have a color of its own, and the legend can stand over the plot.",
            live,
        ))
}

// example: area
fn area() -> impl IntoView {
    let series = vec![basic::ChartSeries::new("Desktop")];
    let chart = basic::chart(series, visitors())
        .kind(basic::ChartKind::Area)
        .curve(basic::ChartCurve::Natural)
        .category_format(short)
        .indicator(basic::ChartIndicator::Line)
        .margin(SIDES);
    kivact::ui::card(chart)
        .header(
            basic::card_header("Area Chart")
                .description("Showing total visitors for the last 6 months"),
        )
        .footer(trend("January - June 2024", Align::Start))
        .style(style().width(pct(100)))
}
// end example

// example: bar
fn bar() -> impl IntoView {
    let chart = basic::chart(devices(), visitors())
        .category_format(short)
        .indicator(basic::ChartIndicator::Dashed);
    kivact::ui::card(chart)
        .header(basic::card_header("Bar Chart - Multiple").description("January - June 2024"))
        .footer(
            column((
                trending().style(style().align_items(Align::Start)),
                caption("Showing total visitors for the last 6 months"),
            ))
            .style(style().gap(8)),
        )
        .style(style().width(pct(100)))
}
// end example

// example: line
fn line() -> impl IntoView {
    let chart = basic::chart(devices(), visitors())
        .kind(basic::ChartKind::Line)
        .curve(basic::ChartCurve::Monotone)
        .category_format(short)
        .margin(SIDES);
    kivact::ui::card(chart)
        .header(basic::card_header("Line Chart - Multiple").description("January - June 2024"))
        .footer(trend(
            "Showing total visitors for the last 6 months",
            Align::Start,
        ))
        .style(style().width(pct(100)))
}
// end example

// example: pie
fn pie() -> impl IntoView {
    let browsers = ["Chrome", "Safari", "Firefox", "Edge", "Other"].map(basic::ChartSeries::new);
    let visitors = [275.0, 200.0, 287.0, 173.0, 190.0];
    let total: f64 = visitors.iter().sum();
    let chart = basic::chart(
        browsers.to_vec(),
        vec![basic::ChartRow::new("Visitors", visitors)],
    )
    .kind(basic::ChartKind::Pie)
    .inner_radius(60.0)
    .center(basic::chart_total(total).label("Visitors"))
    .style(style().size(250, 250).align_self(Align::Center));
    kivact::ui::card(chart)
        .header(
            basic::card_header("Pie Chart - Donut with Text").description("January - June 2024"),
        )
        .footer(trend(
            "Showing total visitors for the last 6 months",
            Align::Center,
        ))
        .style(style().width(pct(100)))
}
// end example

// example: radial
fn radial() -> impl IntoView {
    let series = vec![basic::ChartSeries::new("Safari").color(basic::CHART_2)];
    let chart = basic::chart(series, vec![basic::ChartRow::new("Visitors", [1260.0])])
        .kind(basic::ChartKind::Radial)
        .end_angle(100.0)
        .inner_radius(64.0)
        .outer_radius(94.0)
        .track_width(12.0)
        .center(
            basic::chart_total(1260.0)
                .label("Visitors")
                .style(style().font_size(36)),
        )
        .style(style().size(210, 210).align_self(Align::Center));
    kivact::ui::card(chart)
        .header(basic::card_header("Radial Chart - Shape").description("January - June 2024"))
        .footer(trend(
            "Showing total visitors for the last 6 months",
            Align::Center,
        ))
        .style(style().width(pct(100)))
}
// end example

// example: radar
fn radar() -> impl IntoView {
    let series = vec![
        basic::ChartSeries::new("Desktop"),
        basic::ChartSeries::new("Mobile").fill_opacity(1.0),
    ];
    let chart = basic::chart(series, visitors())
        .kind(basic::ChartKind::Radar)
        .indicator(basic::ChartIndicator::Line)
        .style(style().size(250, 250).align_self(Align::Center));
    kivact::ui::card(chart)
        .header(
            basic::card_header("Radar Chart - Multiple")
                .description("Showing total visitors for the last 6 months")
                .style(style().padding_bottom(16)),
        )
        .footer(trend("January - June 2024", Align::Center))
        .style(style().width(pct(100)))
}
// end example

// example: stacked
fn stacked() -> impl IntoView {
    let series = vec![
        basic::ChartSeries::new("Desktop").icon("app-window"),
        basic::ChartSeries::new("Mobile").icon("phone"),
    ];
    basic::chart(series, visitors())
        .stacked(true)
        .orientation(Orientation::Horizontal)
        .category_format(short)
        .value_axis(true)
        .value_format(|value| format!("{value:.0}k"))
        .cursor(true)
        .legend(basic::ChartLegend::Bottom)
}
// end example

// example: live
fn live() -> impl IntoView {
    let rows = signal(visitors());
    let next = move || {
        rows.update(|rows| rows.rotate_left(1));
    };
    let series = vec![
        basic::ChartSeries::new("Desktop").color(rgb(0x2563eb)),
        basic::ChartSeries::new("Mobile").color(rgb(0xe11d48)),
    ];
    column((
        basic::chart(series, rows)
            .kind(basic::ChartKind::Line)
            .dots(true)
            .category_format(short)
            .value_axis(true)
            .tooltip_title_format(|month| format!("{month} 2024"))
            .legend(basic::ChartLegend::Top),
        button("Next month")
            .variant(ButtonVariant::Outline)
            .on_press(next)
            .style(style().align_self(Align::Start)),
    ))
    .style(style().gap(16).width(pct(100)))
}
// end example

/// Room for half a label on both sides of the plot.
const SIDES: Edges<f64> = Edges {
    top: 0.0,
    right: 12.0,
    bottom: 0.0,
    left: 12.0,
};

/// "Jan" of "January".
fn short(month: &str) -> String {
    month.chars().take(3).collect()
}

fn devices() -> Vec<basic::ChartSeries> {
    ["Desktop", "Mobile"].map(basic::ChartSeries::new).to_vec()
}

fn visitors() -> Vec<basic::ChartRow> {
    vec![
        basic::ChartRow::new("January", [186.0, 80.0]),
        basic::ChartRow::new("February", [305.0, 200.0]),
        basic::ChartRow::new("March", [237.0, 120.0]),
        basic::ChartRow::new("April", [73.0, 190.0]),
        basic::ChartRow::new("May", [209.0, 130.0]),
        basic::ChartRow::new("June", [214.0, 140.0]),
    ]
}

/// The footer of the cards: a trend and what the chart shows.
fn trend(shown: &'static str, align: Align) -> impl IntoView {
    column((trending(), caption(shown))).style(style().gap(8).width(pct(100)).align_items(align))
}

fn trending() -> kivact::view::Node {
    row((
        text("Trending up by 5.2% this month").style(style().font_weight(500).line_height(1.0)),
        icon("trending-up"),
    ))
    .style(style().gap(8).align_items(Align::Center))
}

fn caption(shown: &'static str) -> impl IntoView {
    text(shown).style(style().line_height(1.0).color(basic::MUTED_FOREGROUND))
}
