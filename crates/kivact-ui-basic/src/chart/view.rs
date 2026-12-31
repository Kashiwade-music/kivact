//! Role: The Chart component: canvas, keys, entrance, legend and description.

use super::model::{
    ChartCurve, ChartIndicator, ChartKind, ChartLegend, ChartRow, ChartSeries, Target,
};
use super::plot::Plot;
use super::tooltip::{Card, legend as legend_view};
use kivact::component;
use kivact::geometry::{Edges, Rect, Size};
use kivact::i18n::{FractionDigits, Grouping, Locale, NumberStyle, use_locale};
use kivact::i18n::{message, message_with};
use kivact::motion::{Animated, Easing, Transition};
use kivact::state::{IntoValue, Signal, Value, memo, signal};
use kivact::style::{Align, Justify, Position, pct, style};
use kivact::view::{
    Element, Handled, IntoView, Key, KeyEvent, Node, Orientation, PointerEvent, PointerPhase, Role,
    View, column, node, node_ref, show,
};
use std::rc::Rc;

/// A chart of the rows of `data`, with one value for each of `series` (chart.tsx).
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact_ui_basic as basic;
///
/// fn visitors() -> impl IntoView {
///     let series = vec![
///         basic::ChartSeries::new("Desktop"),
///         basic::ChartSeries::new("Mobile"),
///     ];
///     let data = vec![
///         basic::ChartRow::new("January", [186.0, 80.0]),
///         basic::ChartRow::new("February", [305.0, 200.0]),
///     ];
///     basic::chart(series, data).kind(basic::ChartKind::Line)
/// }
/// ```
///
/// It is as wide as its container with the proportions 16 to 9; set another
/// size with `.style(..)`. Props:
///
/// - `kind` ([`ChartKind::Bar`]) is the kind of chart.
/// - `stacked` (false) puts the bars or areas of a row on top of each other,
///   and `orientation` lays bars out sideways.
/// - `curve` (straight lines), `dots` (false) and `bar_radius` (4) shape lines
///   and bars.
/// - `grid` and `category_axis` are drawn unless they are false, and
///   `value_axis` when it is true. Labels of the category axis that would be
///   closer than `label_gap` (5) are left out, from the last one backwards.
/// - `legend` ([`ChartLegend::Hidden`]) names the series over or under the plot,
///   each with the icon of the series; with `legend_icons(false)` all have the
///   mark in their color.
/// - `category_format` and `value_format` write the labels of the axes and,
///   for values, the tooltip and the accessible text.
/// - `tooltip` (true) shows the values of the row, slice or ring under the
///   pointer or chosen with the arrow keys. `indicator` is the mark of a series
///   in it and `tooltip_title` (true) its first line, the row's label or what
///   `tooltip_title_format` makes of it. `tooltip_row` builds the line of a
///   series itself, from the series and its value. `cursor` (false) marks the
///   row in the plot.
/// - `margin` (5 on each side) is the free edge around the plot.
/// - `inner_radius`, `outer_radius` (80% of the space), `start_angle` (0) and
///   `end_angle` (360) shape pie and radial charts. Angles are in degrees,
///   counterclockwise from the right.
/// - `track_width` draws the track of a radial ring as a full circle of that
///   width; without it the track is as wide as the ring and as long as the angle.
/// - `center` is a view in the middle of the plot, such as the
///   [`chart_total`](crate::chart_total()) of a pie.
/// - `animated` (true) draws the chart in when it appears.
///
/// The chart is an image named by its kind and series, and described by its
/// data as text, so assistive technology reads the values the picture shows.
#[component]
pub fn chart(
    series: Value<Vec<ChartSeries>>,
    data: Value<Vec<ChartRow>>,
    #[prop(default = ChartKind::Bar)] kind: Value<ChartKind>,
    #[prop(default = false)] stacked: Value<bool>,
    #[prop(default = Orientation::Vertical)] orientation: Value<Orientation>,
    #[prop(default = ChartCurve::Linear)] curve: Value<ChartCurve>,
    #[prop(default = false)] dots: Value<bool>,
    #[prop(default = 4.0)] bar_radius: Value<f64>,
    #[prop(default = true)] grid: Value<bool>,
    #[prop(default = true)] category_axis: Value<bool>,
    #[prop(default = 5.0)] label_gap: Value<f64>,
    #[prop(default = false)] value_axis: Value<bool>,
    category_format: Option<Rc<dyn Fn(&str) -> String>>,
    value_format: Option<Rc<dyn Fn(f64) -> String>>,
    #[prop(default = true)] tooltip: Value<bool>,
    #[prop(default = true)] tooltip_title: Value<bool>,
    tooltip_title_format: Option<Rc<dyn Fn(&str) -> String>>,
    tooltip_row: Option<Rc<dyn Fn(&ChartSeries, f64) -> View>>,
    #[prop(default = ChartIndicator::Dot)] indicator: Value<ChartIndicator>,
    #[prop(default = false)] cursor: Value<bool>,
    #[prop(default = ChartLegend::Hidden)] legend: Value<ChartLegend>,
    #[prop(default = true)] legend_icons: Value<bool>,
    #[prop(default = Edges::all(5.0))] margin: Value<Edges<f64>>,
    inner_radius: Option<Value<f64>>,
    outer_radius: Option<Value<f64>>,
    #[prop(default = 0.0)] start_angle: Value<f64>,
    #[prop(default = 360.0)] end_angle: Value<f64>,
    track_width: Option<Value<f64>>,
    center: Option<View>,
    #[prop(default = true)] animated: bool,
) -> impl Element {
    let format = value_format.unwrap_or_else(|| default_format(use_locale()));
    let plot = Rc::new(Plot {
        series,
        data,
        kind,
        stacked,
        horizontal: memo(move || orientation.get() == Orientation::Horizontal),
        curve,
        dots,
        bar_radius,
        grid,
        category_axis,
        label_gap,
        value_axis,
        cursor,
        margin,
        inner_radius,
        outer_radius,
        start_angle,
        end_angle,
        track_width,
        reveal: entrance(kind.get_untracked(), animated),
        format: format.clone(),
        category_format: category_format.unwrap_or_else(|| Rc::new(str::to_owned)),
    });
    let card = Card {
        series,
        indicator,
        has_title: tooltip_title,
        title_format: tooltip_title_format,
        row: tooltip_row,
        format,
    };
    let legend_at = move |place| legend_at(place, legend, series, legend_icons);
    column((
        legend_at(ChartLegend::Top),
        plot_box(plot, card, tooltip, center),
        legend_at(ChartLegend::Bottom),
    ))
    .base_style(
        style()
            .width(pct(100))
            .min_width(0)
            .aspect_ratio(16.0 / 9.0)
            .flex_shrink(0.0),
    )
}

/// The legend, while `chosen` is this `place`.
fn legend_at(
    place: ChartLegend,
    chosen: Value<ChartLegend>,
    series: Value<Vec<ChartSeries>>,
    shows_icons: Value<bool>,
) -> impl IntoView {
    show(
        move || chosen.get() == place && series.with(|series| !series.is_empty()),
        move || legend_view(series, place, shows_icons),
    )
}

/// How far the entrance has played. Bars grow at once; the other kinds are
/// drawn from their first point to the last.
fn entrance(kind: ChartKind, animated: bool) -> Value<f64> {
    if !animated {
        return 1.0.into_value();
    }
    let duration = if kind == ChartKind::Bar {
        400.0
    } else {
        1500.0
    };
    Animated::from(0.0, 1.0, Transition::tween(duration, Easing::Ease)).into_value()
}

/// The canvas with the tooltip card and the center view over it.
fn plot_box(plot: Rc<Plot>, card: Card, tooltip: Value<bool>, center: Option<View>) -> Node {
    let canvas_ref = node_ref();
    let bounds = canvas_ref.rect();
    let focused = canvas_ref.focused();
    let choice = signal(Choice::Nothing);
    let target = {
        let plot = plot.clone();
        memo(move || {
            let rect = bounds.get()?;
            let size = Size::new(rect.width, rect.height);
            match choice.get() {
                _ if !tooltip.get() => None,
                Choice::Nothing => None,
                Choice::Point(at) => plot.at(size, at),
                // The keys choose only while the chart has the focus.
                Choice::Index(_) if !focused.get() => None,
                Choice::Index(index) => plot.index(size, index),
            }
        })
    };
    let canvas = canvas(&plot, target)
        .node_ref(canvas_ref)
        .focusable(tooltip)
        .on_key({
            let plot = plot.clone();
            move |event: KeyEvent| arrow(&plot, bounds, choice, target, &event)
        })
        .on_pointer(move |event: PointerEvent| match event.phase() {
            PointerPhase::Down(_) | PointerPhase::Move | PointerPhase::Enter => {
                choice.set(Choice::Point(event.pos()));
            }
            PointerPhase::Leave | PointerPhase::Cancel => choice.set(Choice::Nothing),
            PointerPhase::Up(_) => {}
        });
    let center = center.map(|center| {
        node().hit_testable(false).child(center).style(
            style()
                .position(Position::Absolute)
                .inset(0)
                .align_items(Align::Center)
                .justify_content(Justify::Center),
        )
    });
    let is_shown = memo(move || target.with(Option::is_some));
    let card = show(is_shown, move || card.clone().view(target, bounds));
    node()
        .style(
            style()
                .width(pct(100))
                .flex_grow(1.0)
                .flex_basis(0)
                .min_height(0),
        )
        .child((canvas, center, card))
}

/// The picture of `plot` as an image that says what it shows.
fn canvas(plot: &Rc<Plot>, target: Value<Option<Target>>) -> Node {
    let details = {
        let plot = plot.clone();
        memo(move || describe(&plot))
    };
    let plot = plot.clone();
    node()
        .with_node(|root| root.role(Role::Image))
        .name(chart_name(plot.kind, plot.series))
        .description(details)
        .style(style().width(pct(100)).flex_grow(1.0).min_height(0))
        .draw(move |d, size| {
            target.with(|target| plot.paint(d, size, target.as_ref().map(|(hit, _)| hit)));
        })
}

/// What the reader chose in the plot.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Choice {
    Nothing,
    /// What lies under this point of the canvas.
    Point(kivact::geometry::Point),
    /// This row, slice or ring.
    Index(usize),
}

/// Move the choice with the arrow keys; Escape clears it.
fn arrow(
    plot: &Plot,
    bounds: Value<Option<Rect>>,
    choice: Signal<Choice>,
    target: Value<Option<Target>>,
    event: &KeyEvent,
) -> Handled {
    let chosen = target.with_untracked(|target| target.as_ref().map(|(hit, _)| hit.index));
    let next = match (event.key(), chosen) {
        (Key::ArrowRight | Key::ArrowDown, None) | (Key::Home, _) => 0,
        (Key::ArrowRight | Key::ArrowDown, Some(index)) => index + 1,
        (Key::ArrowLeft | Key::ArrowUp, Some(index)) => index.saturating_sub(1),
        (Key::Escape, Some(_)) => {
            choice.set(Choice::Nothing);
            return Handled::Yes;
        }
        _ => return Handled::No,
    };
    let size = bounds.get_untracked().map_or(Size::new(0.0, 0.0), |rect| {
        Size::new(rect.width, rect.height)
    });
    if plot.index(size, next).is_some() {
        choice.set(Choice::Index(next));
    }
    Handled::Yes
}

/// The default value text: the app's locale, at most three decimals, grouped.
/// The locale is read where the text is written, so a locale change draws and
/// describes the chart again.
pub(super) fn default_format(locale: Value<Locale>) -> Rc<dyn Fn(f64) -> String> {
    Rc::new(move |value: f64| {
        if !value.is_finite() {
            return "-".to_owned();
        }
        // A value that rounds to zero at three decimals is written without its sign.
        let value = if value.abs() < 0.0005 { 0.0 } else { value };
        locale.with(|locale| {
            locale.format_number(
                value,
                NumberStyle {
                    fraction_digits: FractionDigits::Range { min: 0, max: 3 },
                    grouping: Grouping::Locale,
                },
            )
        })
    })
}

/// The data as text, row by row: `January: Desktop 186, Mobile 80; February: ...`.
fn describe(plot: &Plot) -> String {
    plot.series.with(|series| {
        plot.data.with(|rows| {
            rows.iter()
                .map(|row| {
                    let values = series
                        .iter()
                        .enumerate()
                        .map(|(i, series)| {
                            let value = row.values.get(i).copied().unwrap_or(0.0);
                            format!("{} {}", series.label, (plot.format)(value))
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!("{}: {values}", row.label)
                })
                .collect::<Vec<_>>()
                .join("; ")
        })
    })
}

/// The accessible name: `Bar chart: Desktop, Mobile`.
fn chart_name(kind: Value<ChartKind>, series: Value<Vec<ChartSeries>>) -> Value<String> {
    let names = [
        message("basic.chart.bar", "Bar chart"),
        message("basic.chart.line", "Line chart"),
        message("basic.chart.area", "Area chart"),
        message("basic.chart.pie", "Pie chart"),
        message("basic.chart.radar", "Radar chart"),
        message("basic.chart.radial", "Radial chart"),
    ];
    message_with("basic.chart.summary", "{kind}: {series}", move || {
        let kind = match kind.get() {
            ChartKind::Bar => names[0].get(),
            ChartKind::Line => names[1].get(),
            ChartKind::Area => names[2].get(),
            ChartKind::Pie => names[3].get(),
            ChartKind::Radar => names[4].get(),
            ChartKind::Radial => names[5].get(),
        };
        let labels = series.with(|series| {
            let labels: Vec<&str> = series.iter().map(|series| series.label.as_str()).collect();
            labels.join(", ")
        });
        [("kind", kind), ("series", labels)]
    })
}
