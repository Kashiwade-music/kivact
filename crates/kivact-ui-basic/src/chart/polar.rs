//! Role: Angles and sectors shared by the pie, radial and radar charts.
//!
//! Angles are in degrees, counterclockwise from the right.

use super::model::Frame;
use kivact::draw::Path;
use kivact::geometry::{Point, Rect, Size};

/// The share of the free radius a polar plot takes; its labels use the rest.
const OUTER_SHARE: f64 = 0.8;

/// The middle of the plot and its outer radius.
pub(super) fn disc(size: Size, f: &Frame) -> (Point, f64) {
    let plot = Rect::new(
        f.margin.left,
        f.margin.top,
        (size.width - f.margin.left - f.margin.right).max(1.0),
        (size.height - f.margin.top - f.margin.bottom).max(1.0),
    );
    let center = Point::new(plot.x + plot.width / 2.0, plot.y + plot.height / 2.0);
    let free = plot.width.min(plot.height) / 2.0;
    (
        center,
        f.outer_radius.unwrap_or(free * OUTER_SHARE).max(1.0),
    )
}

/// The point `radius` away from `center` at `degrees`.
pub(super) fn polar(center: Point, radius: f64, degrees: f64) -> Point {
    let radians = degrees.to_radians();
    Point::new(
        center.x + radius * radians.cos(),
        center.y - radius * radians.sin(),
    )
}

/// The distance of `at` from `center` and its angle in `0..360`.
pub(super) fn locate(center: Point, at: Point) -> (f64, f64) {
    let (dx, dy) = (at.x - center.x, center.y - at.y);
    (dx.hypot(dy), dy.atan2(dx).to_degrees().rem_euclid(360.0))
}

/// Whether `angle` lies on the way from `start` to `end`.
pub(super) fn is_between(angle: f64, start: f64, end: f64) -> bool {
    let (low, high) = (start.min(end), start.max(end));
    (angle - low).rem_euclid(360.0) <= high - low
}

/// The ring sector between two radii, from the angle `start` to `end`.
pub(super) fn sector(center: Point, inner: f64, outer: f64, start: f64, end: f64) -> Path {
    let is_counterclockwise = end >= start;
    // A canvas counts its angles clockwise.
    let edge = Path::new().move_to(polar(center, outer, start)).arc(
        center,
        outer,
        -start,
        -end,
        is_counterclockwise,
    );
    if inner > 0.0 {
        edge.line_to(polar(center, inner, end))
            .arc(center, inner, -end, -start, !is_counterclockwise)
            .close()
    } else {
        edge.line_to(center).close()
    }
}
