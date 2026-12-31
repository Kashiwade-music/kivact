//! Role: The curves of line and area charts.

use super::model::ChartCurve;
use kivact::draw::Path;
use kivact::geometry::Point;

/// Continue `path`, which stands at the first of `points`, through the others.
pub(super) fn trace(path: Path, points: &[Point], curve: ChartCurve) -> Path {
    match curve {
        // Two points have one smooth curve: the straight line.
        _ if points.len() < 3 && curve != ChartCurve::Step => straight(path, points),
        ChartCurve::Linear => straight(path, points),
        ChartCurve::Monotone => monotone(path, points),
        ChartCurve::Natural => natural(path, points),
        ChartCurve::Step => steps(path, points),
    }
}

fn straight(path: Path, points: &[Point]) -> Path {
    points
        .iter()
        .skip(1)
        .fold(path, |path, point| path.line_to(*point))
}

fn steps(path: Path, points: &[Point]) -> Path {
    points.windows(2).fold(path, |path, pair| {
        let middle = (pair[0].x + pair[1].x) / 2.0;
        path.line_to(Point::new(middle, pair[0].y))
            .line_to(Point::new(middle, pair[1].y))
            .line_to(pair[1])
    })
}

/// Cubic curves whose slope at each point is limited so that the curve stays
/// between its points (Steffen's method).
fn monotone(path: Path, points: &[Point]) -> Path {
    let slope = |a: Point, b: Point| {
        if a.x == b.x {
            0.0
        } else {
            (b.y - a.y) / (b.x - a.x)
        }
    };
    let last = points.len() - 1;
    let mut slopes = vec![0.0; points.len()];
    for i in 1..last {
        let (before, after) = (
            slope(points[i - 1], points[i]),
            slope(points[i], points[i + 1]),
        );
        if before * after > 0.0 {
            let (left, right) = (points[i].x - points[i - 1].x, points[i + 1].x - points[i].x);
            let mean = (before * right + after * left) / (left + right);
            let limit = (2.0 * before.abs().min(after.abs())).min(mean.abs());
            slopes[i] = limit * before.signum();
        }
    }
    slopes[0] = (3.0 * slope(points[0], points[1]) - slopes[1]) / 2.0;
    slopes[last] = (3.0 * slope(points[last - 1], points[last]) - slopes[last - 1]) / 2.0;
    points.windows(2).enumerate().fold(path, |path, (i, pair)| {
        let third = (pair[1].x - pair[0].x) / 3.0;
        path.cubic_to(
            Point::new(pair[0].x + third, pair[0].y + third * slopes[i]),
            Point::new(pair[1].x - third, pair[1].y - third * slopes[i + 1]),
            pair[1],
        )
    })
}

/// The natural cubic spline: continuous curvature, none at the two ends.
fn natural(path: Path, points: &[Point]) -> Path {
    let xs: Vec<f64> = points.iter().map(|point| point.x).collect();
    let ys: Vec<f64> = points.iter().map(|point| point.y).collect();
    let (x, y) = (controls(&xs), controls(&ys));
    (1..points.len()).fold(path, |path, i| {
        path.cubic_to(
            Point::new(x[i - 1].0, y[i - 1].0),
            Point::new(x[i - 1].1, y[i - 1].1),
            points[i],
        )
    })
}

/// The two control values of each stretch of a natural spline through at
/// least three `knots`: a tridiagonal system, solved forwards and backwards.
fn controls(knots: &[f64]) -> Vec<(f64, f64)> {
    let count = knots.len() - 1;
    let mut diagonal = vec![2.0; count];
    let mut right = vec![knots[0] + 2.0 * knots[1]; count];
    for i in 1..count {
        let is_last = i == count - 1;
        let (below, middle, value) = if is_last {
            (2.0, 7.0, 8.0 * knots[i] + knots[i + 1])
        } else {
            (1.0, 4.0, 4.0 * knots[i] + 2.0 * knots[i + 1])
        };
        let factor = below / diagonal[i - 1];
        diagonal[i] = middle - factor;
        right[i] = value - factor * right[i - 1];
    }
    let mut first = vec![0.0; count];
    first[count - 1] = right[count - 1] / diagonal[count - 1];
    for i in (0..count - 1).rev() {
        first[i] = (right[i] - first[i + 1]) / diagonal[i];
    }
    (0..count)
        .map(|i| {
            let second = if i == count - 1 {
                (knots[count] + first[i]) / 2.0
            } else {
                2.0 * knots[i + 1] - first[i + 1]
            };
            (first[i], second)
        })
        .collect()
}
