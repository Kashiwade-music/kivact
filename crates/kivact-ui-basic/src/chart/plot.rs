//! Role: Chart options, and painting and hit-testing dispatched by chart kind.

use super::model::{ChartCurve, ChartKind, ChartRow, ChartSeries, Frame, Hit, Target};
use super::{cartesian, pie, radar};
use kivact::draw::Draw;
use kivact::geometry::{Edges, Point, Size};
use kivact::state::Value;
use std::rc::Rc;

/// What a chart shows and how: everything painting and hit-testing read.
#[derive(Clone)]
pub(super) struct Plot {
    pub(super) series: Value<Vec<ChartSeries>>,
    pub(super) data: Value<Vec<ChartRow>>,
    pub(super) kind: Value<ChartKind>,
    pub(super) stacked: Value<bool>,
    pub(super) horizontal: Value<bool>,
    pub(super) curve: Value<ChartCurve>,
    pub(super) dots: Value<bool>,
    pub(super) bar_radius: Value<f64>,
    pub(super) grid: Value<bool>,
    pub(super) category_axis: Value<bool>,
    pub(super) label_gap: Value<f64>,
    pub(super) value_axis: Value<bool>,
    pub(super) cursor: Value<bool>,
    pub(super) margin: Value<Edges<f64>>,
    pub(super) inner_radius: Option<Value<f64>>,
    pub(super) outer_radius: Option<Value<f64>>,
    pub(super) start_angle: Value<f64>,
    pub(super) end_angle: Value<f64>,
    pub(super) track_width: Option<Value<f64>>,
    pub(super) reveal: Value<f64>,
    pub(super) format: Rc<dyn Fn(f64) -> String>,
    pub(super) category_format: Rc<dyn Fn(&str) -> String>,
}

impl Plot {
    /// Read every value and hand it to `f`.
    fn with<R>(&self, f: impl FnOnce(&Frame) -> R) -> R {
        self.series.with(|series| {
            self.data.with(|rows| {
                f(&Frame {
                    series,
                    rows,
                    kind: self.kind.get(),
                    stacked: self.stacked.get(),
                    horizontal: self.horizontal.get(),
                    curve: self.curve.get(),
                    dots: self.dots.get(),
                    bar_radius: self.bar_radius.get(),
                    grid: self.grid.get(),
                    category_axis: self.category_axis.get(),
                    label_gap: self.label_gap.get(),
                    value_axis: self.value_axis.get(),
                    cursor: self.cursor.get(),
                    margin: self.margin.get(),
                    inner_radius: self.inner_radius.map(|radius| radius.get()),
                    outer_radius: self.outer_radius.map(|radius| radius.get()),
                    start_angle: self.start_angle.get(),
                    end_angle: self.end_angle.get(),
                    track_width: self.track_width.map(|width| width.get()),
                    reveal: self.reveal.get(),
                    format: &*self.format,
                    category_format: &*self.category_format,
                })
            })
        })
    }

    pub(super) fn paint(&self, d: &mut Draw, size: Size, hit: Option<&Hit>) {
        self.with(|frame| match frame.kind {
            ChartKind::Bar | ChartKind::Line | ChartKind::Area => {
                cartesian::paint(d, size, frame, hit);
            }
            ChartKind::Pie => pie::paint_pie(d, size, frame),
            ChartKind::Radial => pie::paint_radial(d, size, frame),
            ChartKind::Radar => radar::paint(d, size, frame, hit),
        });
    }

    /// What lies under the point `at` of a plot of `size`.
    pub(super) fn at(&self, size: Size, at: Point) -> Option<Target> {
        self.with(|frame| match frame.kind {
            ChartKind::Bar | ChartKind::Line | ChartKind::Area => cartesian::hit(size, frame, at),
            ChartKind::Pie => pie::pie_at(size, frame, at),
            ChartKind::Radial => pie::radial_at(size, frame, at),
            ChartKind::Radar => radar::hit(size, frame, at),
        })
    }

    /// Row, slice or ring `index`, if there is one.
    pub(super) fn index(&self, size: Size, index: usize) -> Option<Target> {
        self.with(|frame| match frame.kind {
            ChartKind::Bar | ChartKind::Line | ChartKind::Area => {
                cartesian::index(size, frame, index)
            }
            ChartKind::Pie => pie::pie_index(size, frame, index),
            ChartKind::Radial => pie::radial_index(size, frame, index),
            ChartKind::Radar => radar::index(size, frame, index),
        })
    }
}
