//! Role: The outline of a stroke as straight lines, within a fixed error.
//!
//! A path is stroked by walking it once and noting both sides of the pen: a curve is sampled
//! where the pen's edges need it, and each sample gives a point on either side. kurbo's stroker
//! fits curves to the two sides instead, which the rasterizer then cuts into lines again; for the
//! short strokes that interfaces draw, that took half of a stroke's time.
//!
//! Joins and caps follow kurbo's stroker (and so SVG): a join draws its inner side as a bevel,
//! and a bend gentler than the error draws none.
//!
//! Limits: a curve that turns back on itself in a point (a cusp) has no direction there. A path
//! with one is left to kurbo's stroker ([`Stroker::outline`]).

use vello_cpu::kurbo::{
    self, BezPath, Cap, CubicBez, Join, PathEl, Point, QuadBez, Rect, Stroke, StrokeOpts, Vec2,
};

/// The most the outline may lie beside the true one, in device pixels.
const ERROR_PX: f64 = 0.25;
/// How often a curve is halved to find parts that keep one direction.
const HALVINGS: u32 = 8;
/// The most lines one curve becomes.
const MAX_LINES: f64 = 4096.0;

/// Where and how finely a stroke is seen.
#[derive(Clone, Copy, Debug)]
pub(crate) struct View {
    /// Device pixels per unit of the path (at most).
    pub(crate) scale: f64,
    /// The visible part, in the path's coordinates.
    pub(crate) visible: Rect,
}

/// Makes outlines of strokes, in buffers kept from stroke to stroke.
#[derive(Default)]
pub(crate) struct Stroker {
    /// The side of the pen left behind turning right, from the contour's start.
    ahead: Vec<Point>,
    /// The other side, from the contour's start.
    back: Vec<Point>,
    /// The outline made last.
    outline: BezPath,
}

/// A curve the walk cannot follow: it has a cusp.
struct Cusp;

/// The pen of one stroke.
struct Pen<'a> {
    style: &'a Stroke,
    /// Half the width.
    half: f64,
    /// The error allowed, in the path's units.
    error: f64,
    /// The largest turn between two samples of a curve.
    turn: f64,
    /// The largest turn between two points of a cap or a round join.
    arc: f64,
    /// The visible part, grown by what the pen reaches.
    reach: Rect,
}

/// The contour being walked, once it has a direction.
#[derive(Clone, Copy)]
struct Contour {
    start: Point,
    /// The direction it starts in.
    leaves: Vec2,
    at: Point,
    /// The direction it arrives in.
    arrives: Vec2,
}

impl Pen<'_> {
    /// From the middle of the pen to its left edge, when it moves along `tangent`.
    fn side(&self, tangent: Vec2) -> Vec2 {
        Vec2::new(-tangent.y, tangent.x) * (self.half / tangent.hypot())
    }
}

impl Stroker {
    /// The outline of `path` stroked with `style`, to be filled non-zero.
    pub(crate) fn outline(&mut self, path: &BezPath, style: &Stroke, view: View) -> &BezPath {
        let error = ERROR_PX / view.scale;
        let half = 0.5 * style.width;
        let grow = half
            * if style.join == Join::Miter {
                style.miter_limit.max(2.0)
            } else {
                2.0
            };
        // The turn whose chord lies `error` inside the pen's circle.
        let turn = |error: f64| 2.0 * (1.0 - (error / half).min(1.0)).acos();
        let pen = Pen {
            style,
            half,
            error,
            // Half of the error is the pen's edge's, half the curve's.
            turn: turn(0.5 * error),
            arc: turn(0.6 * error).min(std::f64::consts::FRAC_PI_3),
            reach: view.visible.inflate(grow, grow),
        };
        self.outline.truncate(0);
        let walked = if style.dash_pattern.is_empty() {
            self.walk(path.iter(), &pen)
        } else {
            self.walk(
                kurbo::dash(path.iter(), style.dash_offset, &style.dash_pattern),
                &pen,
            )
        };
        if walked.is_err() {
            self.outline = kurbo::stroke(path.iter(), style, &StrokeOpts::default(), 0.5 * error);
        }
        &self.outline
    }

    /// Outline every contour of `elements`.
    fn walk(&mut self, elements: impl Iterator<Item = PathEl>, pen: &Pen) -> Result<(), Cusp> {
        let mut contour: Option<Contour> = None;
        let (mut start, mut at) = (Point::ZERO, Point::ZERO);
        for element in elements {
            match element {
                PathEl::MoveTo(to) => {
                    self.end(contour.take(), pen);
                    (start, at) = (to, to);
                }
                PathEl::LineTo(to) => {
                    self.line(&mut contour, at, to, pen);
                    at = to;
                }
                PathEl::QuadTo(control, to) => {
                    self.curve(&mut contour, QuadBez::new(at, control, to).raise(), pen)?;
                    at = to;
                }
                PathEl::CurveTo(one, two, to) => {
                    self.curve(&mut contour, CubicBez::new(at, one, two, to), pen)?;
                    at = to;
                }
                PathEl::ClosePath => {
                    self.line(&mut contour, at, start, pen);
                    self.close(contour.take(), pen);
                    at = start;
                }
            }
        }
        self.end(contour, pen);
        Ok(())
    }

    /// Turn the pen at `at` towards `tangent`: the contour's start, or a join.
    fn leave(&mut self, contour: &mut Option<Contour>, at: Point, tangent: Vec2, pen: &Pen) {
        match contour {
            Some(known) => self.join(at, known.arrives, tangent, pen),
            None => {
                let side = pen.side(tangent);
                self.ahead.clear();
                self.back.clear();
                self.ahead.push(at - side);
                self.back.push(at + side);
                *contour = Some(Contour {
                    start: at,
                    leaves: tangent,
                    at,
                    arrives: tangent,
                });
            }
        }
    }

    /// Note both edges of the pen at `at`, moving along `tangent`.
    fn sample(&mut self, at: Point, tangent: Vec2, pen: &Pen) {
        let side = pen.side(tangent);
        self.ahead.push(at - side);
        self.back.push(at + side);
    }

    fn line(&mut self, contour: &mut Option<Contour>, from: Point, to: Point, pen: &Pen) {
        let tangent = to - from;
        if tangent == Vec2::ZERO {
            return;
        }
        self.leave(contour, from, tangent, pen);
        self.sample(to, tangent, pen);
        arrive(contour, to, tangent);
    }

    fn curve(
        &mut self,
        contour: &mut Option<Contour>,
        curve: CubicBez,
        pen: &Pen,
    ) -> Result<(), Cusp> {
        let CubicBez { p0, p1, p2, p3 } = curve;
        let nonzero = |arms: [Vec2; 3]| arms.into_iter().find(|arm| *arm != Vec2::ZERO);
        let (Some(leaves), Some(arrives)) = (
            nonzero([p1 - p0, p2 - p0, p3 - p0]),
            nonzero([p3 - p2, p3 - p1, p3 - p0]),
        ) else {
            return Ok(());
        };
        self.leave(contour, p0, leaves, pen);
        self.bend(curve, pen, HALVINGS)?;
        self.sample(p3, arrives, pen);
        arrive(contour, p3, arrives);
        Ok(())
    }

    /// Sample `curve` between its ends.
    fn bend(&mut self, curve: CubicBez, pen: &Pen, halvings: u32) -> Result<(), Cusp> {
        let CubicBez { p0, p1, p2, p3 } = curve;
        let Some(lines) = lines(curve, pen) else {
            if halvings == 0 {
                return Err(Cusp);
            }
            let near = CubicBez::new(
                p0,
                p0.midpoint(p1),
                ((p0.to_vec2() + p1.to_vec2() * 2.0 + p2.to_vec2()) / 4.0).to_point(),
                kurbo::ParamCurve::eval(&curve, 0.5),
            );
            let far = CubicBez::new(
                near.p3,
                ((p1.to_vec2() + p2.to_vec2() * 2.0 + p3.to_vec2()) / 4.0).to_point(),
                p2.midpoint(p3),
                p3,
            );
            self.bend(near, pen, halvings - 1)?;
            // The curve moves on in the middle: a part that turns too fast there was refused.
            let middle = far.p1 - near.p2;
            if middle == Vec2::ZERO {
                return Err(Cusp);
            }
            self.sample(near.p3, middle, pen);
            return self.bend(far, pen, halvings - 1);
        };
        // The powers of `t` of the curve, and so of its direction.
        let (a, b, c) = (
            (p3 - p0) - (p2 - p1) * 3.0,
            ((p2 - p1) - (p1 - p0)) * 3.0,
            (p1 - p0) * 3.0,
        );
        let step = 1.0 / f64::from(lines);
        for i in 1..lines {
            let t = f64::from(i) * step;
            let at = p0 + ((a * t + b) * t + c) * t;
            self.sample(at, (a * (3.0 * t) + b * 2.0) * t + c, pen);
        }
        Ok(())
    }

    /// Join two directions at `at`.
    fn join(&mut self, at: Point, arrives: Vec2, leaves: Vec2, pen: &Pen) {
        let (cross, dot) = (arrives.cross(leaves), arrives.dot(leaves));
        let hypot = cross.hypot(dot);
        if dot > 0.0 && cross.abs() < hypot * (pen.error / pen.half) {
            return;
        }
        let (before, side) = (pen.side(arrives), pen.side(leaves));
        match pen.style.join {
            Join::Bevel => {}
            Join::Miter => {
                if cross != 0.0 && 2.0 * hypot < (hypot + dot) * pen.style.miter_limit.powi(2) {
                    let (outer, inner, sign) = if cross > 0.0 {
                        (&mut self.ahead, &mut self.back, -1.0)
                    } else {
                        (&mut self.back, &mut self.ahead, 1.0)
                    };
                    let along = arrives.cross((side - before) * sign) / cross;
                    outer.push(at + side * sign - leaves * along);
                    inner.push(at);
                }
            }
            Join::Round => {
                let angle = cross.atan2(dot);
                if angle > 0.0 {
                    arc(at, -before, angle, pen, |point| self.ahead.push(point));
                } else {
                    arc(at, before, angle, pen, |point| self.back.push(point));
                }
            }
        }
        self.ahead.push(at - side);
        self.back.push(at + side);
    }

    /// Close the outline of an open contour with its two caps.
    fn end(&mut self, contour: Option<Contour>, pen: &Pen) {
        let Some(contour) = contour else {
            return;
        };
        self.ring(self.ahead.len(), 0);
        cap(
            &mut self.outline,
            pen.style.end_cap,
            contour.at,
            -pen.side(contour.arrives),
            pen,
        );
        for point in self.back.iter().rev() {
            self.outline.line_to(*point);
        }
        cap(
            &mut self.outline,
            pen.style.start_cap,
            contour.start,
            pen.side(contour.leaves),
            pen,
        );
        self.outline.close_path();
    }

    /// Close a closed contour: its two sides are rings.
    fn close(&mut self, contour: Option<Contour>, pen: &Pen) {
        let Some(contour) = contour else {
            return;
        };
        self.join(contour.at, contour.arrives, contour.leaves, pen);
        self.ring(self.ahead.len(), 0);
        self.outline.close_path();
        self.ring(0, self.back.len());
        self.outline.close_path();
    }

    /// Add the first `ahead` points of the one side forwards, or `back` of the other backwards.
    fn ring(&mut self, ahead: usize, back: usize) {
        let points = self.ahead[..ahead]
            .iter()
            .chain(self.back[..back].iter().rev());
        for (i, point) in points.enumerate() {
            if i == 0 {
                self.outline.move_to(*point);
            } else {
                self.outline.line_to(*point);
            }
        }
    }
}

/// The contour has come to `at` along `tangent`.
fn arrive(contour: &mut Option<Contour>, at: Point, tangent: Vec2) {
    if let Some(contour) = contour {
        contour.at = at;
        contour.arrives = tangent;
    }
}

/// How many lines both edges of the pen take along `curve`; `None` when it must be halved first
/// because it does not keep one direction.
fn lines(curve: CubicBez, pen: &Pen) -> Option<u32> {
    let CubicBez { p0, p1, p2, p3 } = curve;
    let points = [p0, p1, p2, p3];
    let r = pen.reach;
    // Out of sight only its ends count: the outline stays closed.
    if points.iter().all(|p| p.x < r.x0)
        || points.iter().all(|p| p.x > r.x1)
        || points.iter().all(|p| p.y < r.y0)
        || points.iter().all(|p| p.y > r.y1)
    {
        return Some(1);
    }
    let chord = p3 - p0;
    let length = chord.hypot();
    let (first, second, third) = (p1 - p0, p2 - p1, p3 - p2);
    // The direction of the curve is a mean of these; an arm of no length gives none.
    let [first, second, third] = match (first == Vec2::ZERO, third == Vec2::ZERO) {
        (false, false) => [first, second, third],
        (true, false) => [second * 2.0, second * 2.0, third],
        (false, true) => [first, second * 2.0, second * 2.0],
        (true, true) => return Some(1),
    };
    let slowest = first
        .dot(chord)
        .min(second.dot(chord))
        .min(third.dot(chord))
        / length;
    if slowest.is_nan() {
        // A curve that ends where it starts, or one without a place at all.
        return (length != 0.0).then_some(1);
    }
    if slowest <= 0.0 {
        return None;
    }
    let bend = |arm: Vec2| arm.cross(chord).abs() / length;
    let flat = 0.5 * pen.error;
    let sideways = bend(first).max(bend(third));
    if sideways <= flat && sideways * pen.half <= flat * slowest {
        return Some(1);
    }
    // Wang's bound for the curve itself, and the turn of its direction for the pen's edges.
    let change = |a: Point, b: Point, c: Point| ((c - b) - (b - a)).hypot();
    let most = change(p0, p1, p2).max(change(p1, p2, p3));
    let turns = (second - first).hypot().max((third - second).hypot());
    let lines = (0.75 * most / flat)
        .sqrt()
        .max(2.0 * turns / (slowest * pen.turn))
        .ceil();
    let steady = turns <= 4.0 * slowest;
    steady.then(|| lines.clamp(1.0, MAX_LINES) as u32)
}

/// The points of the arc round `centre` from `from` by `angle`, without its two ends. They lie a
/// little outside the circle, so that the lines between them enclose what the arc does.
fn arc(centre: Point, from: Vec2, angle: f64, pen: &Pen, mut point: impl FnMut(Point)) {
    let lines = (angle.abs() / pen.arc).ceil().clamp(1.0, MAX_LINES);
    let step = angle / lines;
    let (sin, cos) = step.sin_cos();
    let mut at = from * (step / sin).sqrt();
    for _ in 1..lines as u32 {
        at = Vec2::new(at.x * cos - at.y * sin, at.x * sin + at.y * cos);
        point(centre + at);
    }
}

/// The points of a cap at `at`, from the edge `from` of the pen round to the other.
fn cap(outline: &mut BezPath, cap: Cap, at: Point, from: Vec2, pen: &Pen) {
    match cap {
        Cap::Butt => {}
        Cap::Round => {
            arc(at, from, std::f64::consts::PI, pen, |point| {
                outline.line_to(point)
            });
        }
        Cap::Square => {
            let out = Vec2::new(-from.y, from.x);
            outline.line_to(at + from + out);
            outline.line_to(at - from + out);
        }
    }
}

#[cfg(test)]
mod tests {
    //! Role: Tests of outlines against kurbo's at a far smaller error.
    use super::*;

    /// A straight piece of an outline.
    type Line = (Point, Point);

    /// The lines of `outline`, its contours closed.
    fn lines_of(outline: &BezPath) -> Vec<Line> {
        let mut lines = Vec::new();
        let (mut start, mut at) = (Point::ZERO, Point::ZERO);
        kurbo::flatten(outline, 1e-3, |element| {
            let to = match element {
                PathEl::MoveTo(to) => {
                    lines.push((at, start));
                    start = to;
                    at = to;
                    return;
                }
                PathEl::LineTo(to) => to,
                _ => start,
            };
            lines.push((at, to));
            at = to;
        });
        lines.push((at, start));
        lines
    }

    /// Where the row `y` enters (+1) and leaves (-1) the contours, from left to right.
    fn crossings(lines: &[Line], y: f64) -> Vec<(f64, i32)> {
        let mut found: Vec<(f64, i32)> = lines
            .iter()
            .filter(|(a, b)| (a.y <= y) != (b.y <= y))
            .map(|(a, b)| {
                let x = a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x);
                (x, if a.y < b.y { 1 } else { -1 })
            })
            .collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        found
    }

    fn inside(crossings: &[(f64, i32)], x: f64) -> bool {
        crossings
            .iter()
            .take_while(|c| c.0 < x)
            .map(|c| c.1)
            .sum::<i32>()
            != 0
    }

    fn distance(lines: &[Line], to: Point) -> f64 {
        let near = |(a, b): &Line| {
            let along = *b - *a;
            let t = ((to - *a).dot(along) / along.hypot2().max(1e-300)).clamp(0.0, 1.0);
            (to - (*a + along * t)).hypot()
        };
        lines.iter().map(near).fold(f64::INFINITY, f64::min)
    }

    const WINDOW: Rect = Rect::new(-20.0, -40.0, 140.0, 140.0);

    fn path(svg: &str) -> BezPath {
        BezPath::from_svg(svg).expect("a path of the test")
    }

    /// The farthest a point may lie from the true edge and be on the wrong side of the outline,
    /// and the mean width of the wrong part along the edge, both in device pixels.
    fn error(path: &BezPath, style: &Stroke, scale: f64) -> (f64, f64) {
        let view = View {
            scale,
            visible: WINDOW,
        };
        let mut stroker = Stroker::default();
        let made = lines_of(stroker.outline(path, style, view));
        let truth = kurbo::stroke(path.iter(), style, &StrokeOpts::default(), 1e-4);
        let truth = lines_of(&truth);
        let step = 0.25 / scale;
        let (mut worst, mut wrong) = (0.0_f64, 0.0);
        let mut y = WINDOW.y0 + 0.1 * step;
        while y < WINDOW.y1 {
            let (made, row) = (crossings(&made, y), crossings(&truth, y));
            let mut x = WINDOW.x0 + 0.1 * step;
            while x < WINDOW.x1 {
                if inside(&made, x) != inside(&row, x) {
                    worst = worst.max(distance(&truth, Point::new(x, y)) * scale);
                    wrong += step * step;
                }
                x += step;
            }
            y += step;
        }
        let edge: f64 = truth.iter().map(|(a, b)| a.distance(*b)).sum();
        (worst, wrong / edge * scale)
    }

    #[test]
    fn an_outline_stays_within_the_error_of_the_true_one() {
        let shapes = [
            ("a polygon", "M10 10 L60 12 L20 40 L70 60 L70 20 Z"),
            ("a polyline", "M10 60 L40 10 L70 60 L100 20"),
            ("a curve", "M10 60 C30 -20 60 110 100 20 S 60 90 20 80"),
            ("a tight bend", "M10 40 C 90 40 90 44 10 50"),
            ("a loop", "M10 70 C100 10 10 10 100 70"),
            ("a quadratic", "M5 80 Q60 -40 110 80"),
            ("an oval", "M20 45 C20 5 90 5 90 45 C90 85 20 85 20 45 Z"),
            (
                "straight curves",
                "M10 10 C10 10 90 50 90 50 C70 60 50 70 30 80",
            ),
        ];
        let ends = [
            (Join::Miter, Cap::Butt),
            (Join::Round, Cap::Round),
            (Join::Bevel, Cap::Square),
        ];
        for (name, shape) in shapes {
            let path = path(shape);
            for (width, scale) in [(0.6, 1.0), (3.0, 1.0), (3.0, 2.0), (14.0, 1.0)] {
                for (join, cap) in ends {
                    let plain = Stroke::new(width).with_join(join).with_caps(cap);
                    let dashed = plain.clone().with_dashes(3.0, [12.0, 7.0]);
                    for style in [plain, dashed] {
                        let (worst, mean) = error(&path, &style, scale);
                        let case = format!("{name}, {scale} x {style:?}: {worst:.3} {mean:.3}");
                        assert!(worst <= 1.2 * ERROR_PX, "{case}");
                        assert!(mean <= 0.35 * ERROR_PX, "{case}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_curve_with_a_cusp_is_stroked_too() {
        let cusp = path("M10 70 C90 10 10 10 90 70");
        for style in [
            Stroke::new(4.0),
            Stroke::new(4.0).with_dashes(0.0, [9.0, 5.0]),
        ] {
            let (worst, _) = error(&cusp, &style, 1.0);
            assert!(worst <= 2.0 * ERROR_PX, "{style:?}: {worst}");
        }
    }

    #[test]
    fn what_is_out_of_sight_costs_no_lines_and_changes_nothing_in_sight() {
        let far = path("M-9000 50 C-6000 9000 -3000 -9000 0 50 S 6000 9000 9000 50");
        let style = Stroke::new(3.0);
        let count = |visible| {
            let mut stroker = Stroker::default();
            stroker
                .outline(
                    &far,
                    &style,
                    View {
                        scale: 1.0,
                        visible,
                    },
                )
                .iter()
                .count()
        };
        assert!(count(Rect::new(9500.0, 0.0, 9600.0, 100.0)) < 40);
        assert!(count(Rect::new(-9e3, -9e3, 9e3, 9e3)) > 100);
        let (worst, _) = error(&far, &style, 1.0);
        assert!(worst <= 1.2 * ERROR_PX, "{worst}");
    }

    #[test]
    fn a_stroker_keeps_nothing_of_the_stroke_before() {
        let (first, second) = (path("M0 0 C50 0 50 50 0 50 Z"), path("M0 0 L10 0"));
        let view = View {
            scale: 1.0,
            visible: WINDOW,
        };
        let mut used = Stroker::default();
        used.outline(&first, &Stroke::new(9.0), view);
        let again = used.outline(&second, &Stroke::new(2.0), view).clone();
        let fresh = Stroker::default()
            .outline(&second, &Stroke::new(2.0), view)
            .clone();
        assert_eq!(again, fresh);
    }
}
