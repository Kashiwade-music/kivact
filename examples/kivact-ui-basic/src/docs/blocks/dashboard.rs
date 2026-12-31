//! Block dashboard-01: a sidebar, cards of numbers, a chart and a table.

use super::dashboard_data::VISITORS;
use super::dashboard_sidebar::navigation;
use super::dashboard_table::sections_panel;
use super::parts::divider;
use kivact::prelude::*;
use kivact::style::{Track, linear_gradient};
use kivact::ui::{SidebarVariant, badge, sidebar_provider, sidebar_trigger, toggle_group};
use kivact_ui_basic as basic;

// example: dashboard-01
pub(super) fn block() -> impl IntoView {
    let content = column((
        section_cards(),
        column(visitors_card()).style(style().padding_x(24)),
        sections_panel(),
    ));
    let page = column((
        site_header(),
        scroll(content.style(style().gap(24).padding_y(24)))
            .style(style().flex_grow(1).min_height(0)),
    ));
    sidebar_provider(
        signal(true),
        navigation,
        page.style(style().height(pct(100))),
    )
    .width(288.0)
    .variant(SidebarVariant::Inset)
}

fn site_header() -> impl IntoView {
    let title = text("Documents")
        .role(Role::Heading)
        .level(1)
        .style(style().font_size(16).line_height(1.5).font_weight(500));
    row((
        sidebar_trigger().style(style().margin_left(-4)),
        row(divider()).style(style().margin_x(8)),
        title,
    ))
    .style(
        style()
            .height(48)
            .flex_shrink(0)
            .align_items(Align::Center)
            .gap(8)
            .padding_x(24)
            .border_bottom(1, basic::BORDER),
    )
}

/// A number, how it moved, and what that means.
struct Figure {
    name: &'static str,
    value: &'static str,
    change: &'static str,
    up: bool,
    summary: &'static str,
    detail: &'static str,
}

const FIGURES: [Figure; 4] = [
    Figure {
        name: "Total Revenue",
        value: "$1,250.00",
        change: "+12.5%",
        up: true,
        summary: "Trending up this month",
        detail: "Visitors for the last 6 months",
    },
    Figure {
        name: "New Customers",
        value: "1,234",
        change: "-20%",
        up: false,
        summary: "Down 20% this period",
        detail: "Acquisition needs attention",
    },
    Figure {
        name: "Active Accounts",
        value: "45,678",
        change: "+12.5%",
        up: true,
        summary: "Strong user retention",
        detail: "Engagement exceed targets",
    },
    Figure {
        name: "Growth Rate",
        value: "4.5%",
        change: "+4.5%",
        up: true,
        summary: "Steady performance increase",
        detail: "Meets growth projections",
    },
];

fn section_cards() -> impl IntoView {
    let cards = FIGURES.into_iter().map(figure_card).collect::<Vec<_>>();
    grid(cards).style(
        style()
            .grid_template_columns(Track::repeat_auto_fill(Track::minmax(400, Track::fr(1))))
            .flex_shrink(0)
            .gap(16)
            .padding_x(24),
    )
}

fn figure_card(figure: Figure) -> impl IntoView {
    let trend = if figure.up {
        "trending-up"
    } else {
        "trending-down"
    };
    let value = text(figure.value).style(
        style()
            .font_size(30)
            .line_height(1.2)
            .font_weight(600)
            .tabular_nums(),
    );
    let header = basic::card_header(value)
        .description(figure.name)
        .description_first(true)
        .action(
            badge(figure.change)
                .icon(icon(trend))
                .variant(basic::BadgeVariant::Outline),
        );
    let summary = row((
        text(figure.summary),
        icon(trend).style(style().size(16, 16)),
    ));
    let footer = column((
        summary.style(style().gap(8).font_weight(500)),
        text(figure.detail).style(style().color(basic::MUTED_FOREGROUND)),
    ));
    kivact::ui::card(())
        .header(header)
        .footer(footer.style(style().gap(6).font_size(14).line_height(20.0 / 14.0)))
        .style(|| {
            style().background(
                linear_gradient(0)
                    .stop(basic::PRIMARY.with_alpha(0.05), pct(0))
                    .stop(basic::CARD, pct(100)),
            )
        })
}

/// The visitors of the last days, as many as the toggle says.
fn visitors_card() -> impl IntoView {
    let days = signal(Some(91_usize));
    let ranges = vec![
        ListItem::new(91, "Last 3 months"),
        ListItem::new(31, "Last 30 days"),
        ListItem::new(8, "Last 7 days"),
    ];
    let series = vec![
        basic::ChartSeries::new("Mobile")
            .color(basic::PRIMARY)
            .fill_opacity(0.48)
            .fade_to(0.06),
        basic::ChartSeries::new("Desktop")
            .color(basic::PRIMARY)
            .fill_opacity(0.6)
            .fade_to(0.06),
    ];
    let rows = memo(move || {
        let shown = days.get().unwrap_or(VISITORS.len());
        let start = VISITORS.len() - shown;
        VISITORS
            .iter()
            .enumerate()
            .skip(start)
            .map(|(day, &(desktop, mobile))| {
                basic::ChartRow::new(day_name(day), [f64::from(mobile), f64::from(desktop)])
            })
            .collect::<Vec<_>>()
    });
    let chart = basic::chart(series, rows)
        .kind(basic::ChartKind::Area)
        .stacked(true)
        .curve(basic::ChartCurve::Natural)
        .label_gap(32)
        .style(style().width(pct(100)).height(250));
    kivact::ui::card(column(chart).style(style().padding_x(8).padding_top(24))).header(
        basic::card_header("Total Visitors")
            .description("Total for the last 3 months")
            .action(
                toggle_group("Range", ranges, days)
                    .gap(8.0)
                    .item(|item, _| {
                        text(move || item.with(|item| item.label().to_owned()))
                            .style(style().padding_x(6))
                            .into_view()
                    })
                    .variant(basic::ToggleVariant::Outline),
            ),
    )
}

/// The name of a day, counted from April 1.
fn day_name(day: usize) -> String {
    match day {
        0..30 => format!("Apr {}", day + 1),
        30..61 => format!("May {}", day - 29),
        _ => format!("Jun {}", day - 60),
    }
}
// end example
