//! Role: Paint and hit-test the radar chart.

use super::label::{Anchor, label};
use super::model::{Frame, Hit, Target};
use super::polar::{disc, locate, polar};
use super::scale::Domain;
use crate::color::BORDER;
use kivact::draw::{Draw, Path, Stroke};
use kivact::geometry::{Point, Size};
use kivact::style::TextAlign;

/// The gap between the outer ring and the category labels.
const LABEL_GAP: f64 = 8.0;
/// The radius of the points of the chosen axis, and of every point with `dots`.
const DOT: f64 = 4.0;

/// The web: its middle, radius, value scale and the angle of each axis.
struct Web {
    center: Point,
    radius: f64,
    domain: Domain,
    axes: usize,
}

impl Web {
    fn new(size: Size, f: &Frame) -> Self {
        let (center, radius) = disc(size, f);
        let highest = (0..f.series.len())
            .flat_map(|series| (0..f.rows.len()).map(move |row| (row, series)))
            .map(|(row, series)| f.value(row, series))
            .fold(0.0, f64::max);
        Self {
            center,
            radius,
            domain: Domain::nice(0.0, highest),
            axes: f.rows.len().max(1),
        }
    }

    /// The angle of axis `index`: the first axis points up, the others follow
    /// clockwise.
    fn angle(&self, index: usize) -> f64 {
        90.0 - 360.0 * index as f64 / self.axes as f64
    }

    /// The point of axis `index` at `value`.
    fn point(&self, index: usize, value: f64) -> Point {
        let fraction = self.domain.fraction(value).clamp(0.0, 1.0);
        polar(self.center, self.radius * fraction, self.angle(index))
    }
}

fn polygon(points: &[Point]) -> Option<Path> {
    let (first, rest) = points.split_first()?;
    let path = rest
        .iter()
        .fold(Path::new().move_to(*first), |path, point| {
            path.line_to(*point)
        });
    Some(path.close())
}

/// Paint the chart; `hit` is the axis under the pointer.
pub(super) fn paint(d: &mut Draw, size: Size, f: &Frame, hit: Option<&Hit>) {
    let web = Web::new(size, f);
    if f.grid {
        paint_web(d, &web);
    }
    if f.category_axis {
        paint_labels(d, &web, f);
    }
    if let Some(hit) = hit.filter(|_| f.cursor) {
        let tip = polar(web.center, web.radius, web.angle(hit.index));
        d.line(web.center, tip, Stroke::new(1.0), BORDER);
    }
    for series in 0..f.series.len() {
        let points: Vec<Point> = (0..f.rows.len())
            .map(|row| web.point(row, f.value(row, series) * f.reveal))
            .collect();
        if let Some(shape) = polygon(&points) {
            d.fill_path(&shape, f.fill(series, 0.6));
        }
        for (row, point) in points.iter().enumerate() {
            if f.dots || hit.is_some_and(|hit| hit.index == row) {
                d.circle(*point, DOT, f.color(series));
            }
        }
    }
}

fn paint_web(d: &mut Draw, web: &Web) {
    let stroke = Stroke::new(1.0);
    for tick in web.domain.ticks().into_iter().filter(|tick| *tick > 0.0) {
        let corners: Vec<Point> = (0..web.axes).map(|axis| web.point(axis, tick)).collect();
        if let Some(ring) = polygon(&corners) {
            d.stroke_path(&ring, &stroke, BORDER);
        }
    }
    for axis in 0..web.axes {
        let tip = web.point(axis, web.domain.hi);
        d.line(web.center, tip, stroke.clone(), BORDER);
    }
}

fn paint_labels(d: &mut Draw, web: &Web, f: &Frame) {
    for (axis, text) in f.categories().iter().enumerate() {
        let degrees = web.angle(axis);
        let at = polar(web.center, web.radius + LABEL_GAP, degrees);
        let (cos, sin) = (degrees.to_radians().cos(), degrees.to_radians().sin());
        // Labels lie outside the web: beside it, or over and under its tips.
        let (align, anchor) = if cos > 0.01 {
            (TextAlign::Start, Anchor::Middle)
        } else if cos < -0.01 {
            (TextAlign::End, Anchor::Middle)
        } else if sin > 0.0 {
            (TextAlign::Center, Anchor::Above)
        } else {
            (TextAlign::Center, Anchor::Below)
        };
        label(d, text, at, align, anchor);
    }
}

/// The axis nearest to `at` while the pointer is over the web.
pub(super) fn hit(size: Size, f: &Frame, at: Point) -> Option<Target> {
    let web = Web::new(size, f);
    let (distance, angle) = locate(web.center, at);
    if f.rows.is_empty() || distance > web.radius {
        return None;
    }
    let step = 360.0 / web.axes as f64;
    let turn = (90.0 - angle).rem_euclid(360.0);
    let index = ((turn + step / 2.0) / step) as usize % web.axes;
    Some((
        f.row_hit(index),
        polar(web.center, distance, web.angle(index)),
    ))
}

/// Axis `index`; its tooltip stands halfway up the axis.
pub(super) fn index(size: Size, f: &Frame, index: usize) -> Option<Target> {
    let web = Web::new(size, f);
    let at = polar(web.center, web.radius / 2.0, web.angle(index));
    (index < f.rows.len()).then(|| (f.row_hit(index), at))
}
