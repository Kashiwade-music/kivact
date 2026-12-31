//! Role: The public chart data types, and the values one paint or hit test reads.

use crate::color::{CHART_1, CHART_2, CHART_3, CHART_4, CHART_5};
use kivact::Prop;
use kivact::geometry::{Edges, Point};
use kivact::style::{Color, Icon, Paint, linear_gradient, pct};

/// One data series of a chart: the name shown in the legend and the tooltip, and how it is drawn.
///
/// Without a color, series `i` uses chart color `i % 5` (`--chart-1` to
/// `--chart-5`) of the theme, so a live theme switch recolors it. A color of
/// its own for each theme is a color variable: declare a `ThemeVar<Color>`,
/// set it in both themes, and give `Color::var(&MY_COLOR_VAR)`.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartSeries {
    pub(super) label: String,
    pub(super) color: Option<Color>,
    pub(super) fill_opacity: Option<f64>,
    pub(super) fade_to: Option<f64>,
    pub(super) icon: Option<Icon>,
}

impl ChartSeries {
    /// A series named `label` in the theme's chart color.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            color: None,
            fill_opacity: None,
            fade_to: None,
            icon: None,
        }
    }

    /// The name of the series, as the legend and the tooltip show it.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Show `icon` for the series in the legend and the tooltip, in place of
    /// the mark in its color: `ChartSeries::new("Running").icon("activity")`.
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Draw the series in `color` instead of the theme's chart color.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// How opaque the surface of an area (0.4 when not set) or of a radar
    /// polygon (0.6) is, from 0 to 1.
    pub fn fill_opacity(mut self, opacity: f64) -> Self {
        self.fill_opacity = Some(opacity);
        self
    }

    /// Fade the surface of an area from `fill_opacity` at its top to
    /// `opacity` at its bottom.
    pub fn fade_to(mut self, opacity: f64) -> Self {
        self.fade_to = Some(opacity);
        self
    }
}

/// One category of a chart: its label and one value for each series.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartRow {
    pub(super) label: String,
    pub(super) values: Vec<f64>,
}

impl ChartRow {
    /// A row named `label` with one value per series, in the order of the
    /// series. A missing value counts as 0.
    pub fn new(label: impl Into<String>, values: impl IntoIterator<Item = f64>) -> Self {
        Self {
            label: label.into(),
            values: values.into_iter().collect(),
        }
    }
}

/// How a [`chart`](crate::chart()) draws its data.
///
/// Bar, line and area charts draw one mark per series for each row. Pie and
/// radial charts draw one slice or ring per series, sized by the sum of its
/// values over all rows. A radar chart draws one polygon per series with one
/// axis per row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum ChartKind {
    /// Bars side by side for each row, or on top of each other when `stacked`.
    #[default]
    Bar,
    /// A line through the rows for each series.
    Line,
    /// A line with a translucent surface under it for each series.
    Area,
    /// Slices of a disc, or of a ring with an `inner_radius`.
    Pie,
    /// Polygons over a web with one axis per row.
    Radar,
    /// Concentric arcs; the largest series fills the whole angle.
    Radial,
}

/// How the line of a line or area chart runs between its points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum ChartCurve {
    /// Straight from point to point.
    #[default]
    Linear,
    /// A smooth curve that never goes above or below its points.
    Monotone,
    /// The smoothest curve, which may swing beyond its points.
    Natural,
    /// Level steps that change halfway between two points.
    Step,
}

/// Where the legend of a chart stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum ChartLegend {
    /// There is no legend.
    #[default]
    Hidden,
    /// Over the plot.
    Top,
    /// Under the plot.
    Bottom,
}

/// The mark in front of a series in the tooltip; a series with an icon shows
/// that instead.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum ChartIndicator {
    /// A small square.
    #[default]
    Dot,
    /// A vertical bar as high as the row.
    Line,
    /// A dashed vertical line.
    Dashed,
    /// No mark.
    None,
}

/// The data and options of one paint or hit test.
pub(super) struct Frame<'a> {
    pub(super) series: &'a [ChartSeries],
    pub(super) rows: &'a [ChartRow],
    pub(super) kind: ChartKind,
    pub(super) stacked: bool,
    pub(super) horizontal: bool,
    pub(super) curve: ChartCurve,
    pub(super) dots: bool,
    pub(super) bar_radius: f64,
    pub(super) grid: bool,
    pub(super) category_axis: bool,
    pub(super) label_gap: f64,
    pub(super) value_axis: bool,
    pub(super) cursor: bool,
    pub(super) margin: Edges<f64>,
    pub(super) inner_radius: Option<f64>,
    pub(super) outer_radius: Option<f64>,
    pub(super) start_angle: f64,
    pub(super) end_angle: f64,
    pub(super) track_width: Option<f64>,
    /// How much of the entrance has played: 0 to 1.
    pub(super) reveal: f64,
    /// Writes a value of the value axis.
    pub(super) format: &'a dyn Fn(f64) -> String,
    /// Writes a category of the category axis.
    pub(super) category_format: &'a dyn Fn(&str) -> String,
}

impl Frame<'_> {
    /// The value of series `series` in `row`, 0 when missing or not finite.
    pub(super) fn value(&self, row: usize, series: usize) -> f64 {
        self.rows
            .get(row)
            .and_then(|row| row.values.get(series))
            .copied()
            .filter(|value| value.is_finite())
            .unwrap_or(0.0)
    }

    /// The sum of each series over all rows, never negative: the sizes of the
    /// slices or rings.
    pub(super) fn totals(&self) -> Vec<f64> {
        (0..self.series.len())
            .map(|series| {
                let sum: f64 = (0..self.rows.len())
                    .map(|row| self.value(row, series))
                    .sum();
                sum.max(0.0)
            })
            .collect()
    }

    /// The category labels as the axis shows them.
    pub(super) fn categories(&self) -> Vec<String> {
        self.rows
            .iter()
            .map(|row| (self.category_format)(&row.label))
            .collect()
    }

    /// The color of series `index`.
    pub(super) fn color(&self, index: usize) -> Color {
        series_color(self.series, index)
    }

    /// The surface color of series `index`, `opacity` opaque unless it says otherwise.
    pub(super) fn fill(&self, index: usize, opacity: f64) -> Color {
        let own = self.series.get(index).and_then(|s| s.fill_opacity);
        self.color(index).with_alpha(own.unwrap_or(opacity))
    }

    /// The paint of the area of series `index`: its surface color, or a
    /// gradient when it fades.
    pub(super) fn area(&self, index: usize) -> Paint {
        let top = self.fill(index, 0.4);
        match self.series.get(index).and_then(|s| s.fade_to) {
            Some(opacity) => linear_gradient(180)
                .stop(top, pct(5))
                .stop(self.color(index).with_alpha(opacity), pct(95))
                .into(),
            None => top.into(),
        }
    }

    /// The tooltip of row `index`: the value of every series.
    pub(super) fn row_hit(&self, index: usize) -> Hit {
        Hit {
            index,
            title: self.rows.get(index).map(|row| row.label.clone()),
            values: (0..self.series.len())
                .map(|series| (series, self.value(index, series)))
                .collect(),
        }
    }
}

/// The color of series `index`: its own or chart color `index % 5`.
pub(super) fn series_color(series: &[ChartSeries], index: usize) -> Color {
    const CHARTS: [Color; 5] = [CHART_1, CHART_2, CHART_3, CHART_4, CHART_5];
    series
        .get(index)
        .and_then(|series| series.color)
        .unwrap_or(CHARTS[index % CHARTS.len()])
}

/// What the pointer or the arrow keys chose: the tooltip's content.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Hit {
    /// The row, slice or ring; its marks are emphasized.
    pub(super) index: usize,
    /// The tooltip title (the row's label); none for slices and rings.
    pub(super) title: Option<String>,
    /// The series and their values.
    pub(super) values: Vec<(usize, f64)>,
}

/// A hit and the point of the plot its tooltip stands beside.
pub(super) type Target = (Hit, Point);
