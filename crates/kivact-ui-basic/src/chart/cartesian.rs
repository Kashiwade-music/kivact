//! Role: Paint and hit-test the bar, line and area charts.

use super::curve::trace;
use super::label::{Anchor, LABEL_SIZE, label};
use super::model::{ChartKind, Frame, Hit, Target};
use super::scale::{Domain, text_width};
use crate::color::{BORDER, BORDER_VAR, MUTED};
use kivact::draw::{Draw, Layer, Path, Stroke};
use kivact::geometry::{Point, Rect, Size};
use kivact::style::TextAlign;

/// The height of the axis under the plot.
const AXIS_HEIGHT: f64 = 30.0;
/// The gap between the plot and the labels under it.
const LABEL_DROP: f64 = 14.0;
/// The gap between the plot and the labels beside it.
const LABEL_GAP: f64 = 8.0;
/// The gap between the bars of one category.
const BAR_GAP: f64 = 4.0;
/// The free share of a category on each side of its bars.
const CATEGORY_GAP: f64 = 0.1;
/// The radius of the points of the chosen row, and of every point with `dots`.
const DOT: f64 = 4.0;

/// Where the plot lies and how values and categories map onto it.
struct Layout {
    plot: Rect,
    domain: Domain,
    rows: usize,
    horizontal: bool,
    /// Bars stand in the middle of a band; the points of lines start and end
    /// at the edges of the plot.
    has_bands: bool,
}

/// The lowest and the highest value the value axis has to reach.
fn extent(f: &Frame) -> (f64, f64) {
    let stacked = f.stacked && f.kind != ChartKind::Line;
    let (mut lo, mut hi) = (0.0f64, 0.0f64);
    for row in 0..f.rows.len() {
        let values = (0..f.series.len()).map(|series| f.value(row, series));
        let (down, up) = values.fold((0.0f64, 0.0f64), |(down, up), value| {
            if stacked {
                (down + value.min(0.0), up + value.max(0.0))
            } else {
                (down.min(value), up.max(value))
            }
        });
        (lo, hi) = (lo.min(down), hi.max(up));
    }
    (lo, hi)
}

fn widest(labels: impl IntoIterator<Item = String>) -> f64 {
    labels
        .into_iter()
        .map(|text| text_width(&text, LABEL_SIZE))
        .fold(0.0, f64::max)
}

impl Layout {
    fn new(size: Size, f: &Frame) -> Self {
        let horizontal = f.horizontal && f.kind == ChartKind::Bar;
        let (lo, hi) = extent(f);
        let domain = Domain::nice(lo, hi);
        let (below, beside) = if horizontal {
            (f.value_axis, f.category_axis)
        } else {
            (f.category_axis, f.value_axis)
        };
        let gutter = match (beside, horizontal) {
            (false, _) => 0.0,
            (true, true) => widest(f.categories()).min(size.width * 0.4) + LABEL_GAP,
            (true, false) => {
                widest(domain.ticks().into_iter().map(|tick| (f.format)(tick))) + LABEL_GAP
            }
        };
        let left = f.margin.left + gutter;
        let bottom = f.margin.bottom + if below { AXIS_HEIGHT } else { 0.0 };
        Self {
            plot: Rect::new(
                left,
                f.margin.top,
                (size.width - left - f.margin.right).max(1.0),
                (size.height - f.margin.top - bottom).max(1.0),
            ),
            domain,
            rows: f.rows.len(),
            horizontal,
            has_bands: f.kind == ChartKind::Bar,
        }
    }

    /// The start and the length of the category axis.
    fn along(&self) -> (f64, f64) {
        if self.horizontal {
            (self.plot.y, self.plot.height)
        } else {
            (self.plot.x, self.plot.width)
        }
    }

    /// The distance between two categories.
    fn step(&self) -> f64 {
        let (_, length) = self.along();
        if self.has_bands {
            length / self.rows.max(1) as f64
        } else {
            length / self.rows.saturating_sub(1).max(1) as f64
        }
    }

    /// The middle of category `index` along its axis.
    fn center(&self, index: usize) -> f64 {
        let (start, length) = self.along();
        if self.has_bands {
            start + (index as f64 + 0.5) * self.step()
        } else if self.rows == 1 {
            start + length / 2.0
        } else {
            start + index as f64 * self.step()
        }
    }

    /// The category nearest to `at`.
    fn nearest(&self, at: Point) -> usize {
        let (start, _) = self.along();
        let offset = (if self.horizontal { at.y } else { at.x }) - start;
        let steps = offset / self.step();
        let index = if self.has_bands { steps } else { steps + 0.5 };
        (index.max(0.0) as usize).min(self.rows.saturating_sub(1))
    }

    /// Where `value` lies along the value axis.
    fn position(&self, value: f64) -> f64 {
        let fraction = self.domain.fraction(value);
        if self.horizontal {
            self.plot.x + fraction * self.plot.width
        } else {
            self.plot.y + self.plot.height - fraction * self.plot.height
        }
    }

    /// The point `along` the category axis and `across` it.
    fn place(&self, along: f64, across: f64) -> Point {
        if self.horizontal {
            Point::new(across, along)
        } else {
            Point::new(along, across)
        }
    }

    /// The rectangle from `along` to `along + thickness` on the category axis
    /// and between two positions on the value axis.
    fn rect(&self, along: f64, thickness: f64, from: f64, to: f64) -> Rect {
        let (near, length) = (from.min(to), (from - to).abs());
        if self.horizontal {
            Rect::new(near, along, length, thickness)
        } else {
            Rect::new(along, near, thickness, length)
        }
    }
}

/// `v` moved to the middle of a device pixel so a 1 px line stays crisp.
fn crisp(v: f64) -> f64 {
    v.floor() + 0.5
}

/// Paint the chart; `hit` is the chosen row.
pub(super) fn paint(d: &mut Draw, size: Size, f: &Frame, hit: Option<&Hit>) {
    let layout = Layout::new(size, f);
    let (near, far) = (
        layout.position(layout.domain.lo),
        layout.position(layout.domain.hi),
    );
    if f.grid {
        let color = d.theme().get(&BORDER_VAR).with_alpha(0.5);
        let (start, length) = layout.along();
        for tick in layout.domain.ticks() {
            let at = crisp(layout.position(tick));
            let line = (layout.place(start, at), layout.place(start + length, at));
            d.line(line.0, line.1, Stroke::new(1.0), color);
        }
    }
    paint_labels(d, &layout, f);
    if let Some(hit) = hit.filter(|hit| f.cursor && hit.index < f.rows.len()) {
        let center = layout.center(hit.index);
        if layout.has_bands {
            let band = layout.step();
            d.fill_rect(layout.rect(center - band / 2.0, band, near, far), MUTED);
        } else {
            let at = crisp(center);
            let line = (layout.place(at, near), layout.place(at, far));
            d.line(line.0, line.1, Stroke::new(1.0), BORDER);
        }
    }
    match f.kind {
        ChartKind::Bar if f.stacked => paint_stacks(d, &layout, f),
        ChartKind::Bar => paint_bars(d, &layout, f),
        _ => paint_lines(d, &layout, f, hit.map(|hit| hit.index)),
    }
}

/// The labels that fit side by side, as index and center, chosen from the last
/// one backwards: the newest value of a series over time keeps its label.
///
/// `labels` are centers and lengths. A label that would reach over `end` moves
/// back to it, and one that starts before zero or comes closer than `gap` to
/// the next one is left out.
fn thinned(labels: Vec<(f64, f64)>, end: f64, gap: f64) -> Vec<(usize, f64)> {
    let mut limit = end;
    let mut shown = Vec::new();
    for (i, (center, length)) in labels.into_iter().enumerate().rev() {
        let center = if shown.is_empty() {
            center.min(end - length / 2.0)
        } else {
            center
        };
        let start = center - length / 2.0;
        if start >= 0.0 && start + length <= limit {
            shown.push((i, center));
            limit = start - gap;
        }
    }
    shown
}

fn paint_labels(d: &mut Draw, l: &Layout, f: &Frame) {
    let below = l.plot.y + l.plot.height + LABEL_DROP;
    let beside = l.plot.x - LABEL_GAP;
    let mut write = |text: &str, at: f64, is_below: bool| {
        if is_below {
            label(
                d,
                text,
                Point::new(at, below),
                TextAlign::Center,
                Anchor::Below,
            );
        } else {
            label(
                d,
                text,
                Point::new(beside, at),
                TextAlign::End,
                Anchor::Middle,
            );
        }
    };
    if f.value_axis {
        for tick in l.domain.ticks() {
            write(&(f.format)(tick), l.position(tick), l.horizontal);
        }
    }
    if f.category_axis {
        let labels = f.categories();
        let length = |text: &str| {
            if l.horizontal {
                LABEL_SIZE
            } else {
                text_width(text, LABEL_SIZE)
            }
        };
        let end = if l.horizontal {
            l.plot.y + l.plot.height + f.margin.bottom
        } else {
            l.plot.x + l.plot.width + f.margin.right
        };
        let places = labels
            .iter()
            .enumerate()
            .map(|(i, text)| (l.center(i), length(text)));
        for (i, at) in thinned(places.collect(), end, f.label_gap) {
            write(&labels[i], at, !l.horizontal);
        }
    }
}

fn paint_bars(d: &mut Draw, l: &Layout, f: &Frame) {
    let count = f.series.len().max(1) as f64;
    let band = l.step();
    let free = band * (1.0 - 2.0 * CATEGORY_GAP) - BAR_GAP * (count - 1.0);
    // Whole pixels, so that all bars look equally wide.
    let thickness = (free / count).floor().max(1.0);
    let base = l.position(0.0);
    for row in 0..f.rows.len() {
        let first = l.center(row) - band * (0.5 - CATEGORY_GAP);
        for series in 0..f.series.len() {
            let tip = base + (l.position(f.value(row, series)) - base) * f.reveal;
            let start = first + series as f64 * (thickness + BAR_GAP);
            let bar = l.rect(start, thickness, base, tip);
            if tip != base {
                d.rounded_rect(bar, radius_in(bar, f), f.color(series));
            }
        }
    }
}

/// The corner radius of `bar`, no more than half of its sides.
fn radius_in(bar: Rect, f: &Frame) -> f64 {
    f.bar_radius
        .min(bar.width / 2.0)
        .min(bar.height / 2.0)
        .max(0.0)
}

fn paint_stacks(d: &mut Draw, l: &Layout, f: &Frame) {
    let thickness = (l.step() * (1.0 - 2.0 * CATEGORY_GAP)).floor().max(1.0);
    for row in 0..f.rows.len() {
        let start = l.center(row) - thickness / 2.0;
        for sign in [1.0, -1.0] {
            let parts: Vec<(usize, f64)> = (0..f.series.len())
                .map(|series| (series, f.value(row, series)))
                .filter(|(_, value)| value * sign > 0.0)
                .collect();
            let mut from = 0.0;
            for (i, (series, value)) in parts.iter().enumerate() {
                let (base, tip) = (l.position(from), l.position(from + value));
                let bar = l.rect(start, thickness, base, base + (tip - base) * f.reveal);
                let ends = (i == 0, i + 1 == parts.len());
                paint_part(d, bar, ends, l.horizontal != (sign < 0.0), f, *series);
                from += value;
            }
        }
    }
}

/// One part of a stack: only the two outer ends of the stack are round.
/// `ends` says whether the part is the first and the last one. A stack grows
/// up or to the left unless `is_reversed` is false for a horizontal one.
fn paint_part(
    d: &mut Draw,
    bar: Rect,
    (is_first, is_last): (bool, bool),
    is_reversed: bool,
    f: &Frame,
    series: usize,
) {
    let radius = radius_in(bar, f);
    let round = |on: bool| if on { (radius, radius) } else { (0.0, 0.0) };
    let (low, high) = if is_reversed {
        (round(is_first), round(is_last))
    } else {
        (round(is_last), round(is_first))
    };
    // Corners in the order top left, top right, bottom right, bottom left.
    let corners = if f.horizontal {
        [low, high, high, low]
    } else {
        [low, low, high, high]
    };
    d.fill_path(&Path::new().rounded_rect(bar, corners), f.color(series));
}

fn paint_lines(d: &mut Draw, l: &Layout, f: &Frame, chosen: Option<usize>) {
    let is_area = f.kind == ChartKind::Area;
    let stroke = Stroke::new(if is_area { 1.0 } else { 2.0 });
    let mut sums = vec![0.0; f.rows.len()];
    for series in 0..f.series.len() {
        let place = |sums: &[f64]| -> Vec<Point> {
            sums.iter()
                .enumerate()
                .map(|(row, value)| Point::new(l.center(row), l.position(*value)))
                .collect()
        };
        let is_stacked = is_area && f.stacked;
        let base = place(&if is_stacked {
            sums.clone()
        } else {
            vec![0.0; sums.len()]
        });
        for (row, sum) in sums.iter_mut().enumerate() {
            *sum = f.value(row, series) + if is_stacked { *sum } else { 0.0 };
        }
        let points = place(&sums);
        let (Some(first), Some(last)) = (points.first(), base.last()) else {
            return;
        };
        let line = trace(Path::new().move_to(*first), &points, f.curve);
        if is_area {
            // The entrance uncovers an area from its first row to the last.
            let shown = Rect::new(
                0.0,
                0.0,
                l.plot.x + l.plot.width * f.reveal,
                d.size().height,
            );
            let back: Vec<Point> = base.iter().rev().copied().collect();
            let surface = trace(line.clone().line_to(*last), &back, f.curve).close();
            d.layer(Layer::new().clip_rect(shown), |d| {
                d.fill_path(&surface, f.area(series));
                d.stroke_path(&line, &stroke, f.color(series));
            });
        } else {
            d.stroke_path(&line.trim(0.0, f.reveal, 0.0), &stroke, f.color(series));
        }
        let is_complete = f.reveal >= 1.0;
        for (row, point) in points.iter().enumerate() {
            let is_drawn = f.dots || points.len() == 1;
            if (is_drawn && is_complete) || chosen == Some(row) {
                d.circle(*point, DOT, f.color(series));
            }
        }
    }
}

/// The category under `at`, with every series' value.
pub(super) fn hit(size: Size, f: &Frame, at: Point) -> Option<Target> {
    let l = Layout::new(size, f);
    let is_inside = at.x >= l.plot.x
        && at.x <= l.plot.x + l.plot.width
        && at.y >= l.plot.y
        && at.y <= l.plot.y + l.plot.height;
    if f.rows.is_empty() || !is_inside {
        return None;
    }
    let index = l.nearest(at);
    let across = if l.horizontal { at.x } else { at.y };
    Some((f.row_hit(index), l.place(l.center(index), across)))
}

/// Category `index`; its tooltip stands halfway along the value axis.
pub(super) fn index(size: Size, f: &Frame, index: usize) -> Option<Target> {
    let l = Layout::new(size, f);
    let middle = l.position((l.domain.lo + l.domain.hi) / 2.0);
    (index < f.rows.len()).then(|| (f.row_hit(index), l.place(l.center(index), middle)))
}

#[cfg(test)]
mod tests {
    //! Role: Tests of the choice of axis labels.
    use super::thinned;

    #[test]
    fn labels_are_left_out_from_the_last_one_backwards() {
        let labels = |step: f64| (0..5).map(|i| (10.0 + step * i as f64, 20.0)).collect();
        let shown = |step: f64, gap: f64| {
            let end = 20.0 + step * 4.0;
            let shown = thinned(labels(step), end, gap);
            shown.into_iter().map(|(i, _)| i).collect::<Vec<_>>()
        };
        assert_eq!(shown(30.0, 5.0), [4, 3, 2, 1, 0]);
        assert_eq!(shown(30.0, 15.0), [4, 2, 0]);
        assert_eq!(shown(15.0, 5.0), [4, 2, 0]);
    }

    #[test]
    fn the_last_label_moves_back_inside_and_a_cut_first_one_is_left_out() {
        let labels = vec![(5.0, 20.0), (50.0, 20.0), (100.0, 20.0)];
        assert_eq!(thinned(labels, 104.0, 5.0), [(2, 94.0), (1, 50.0)]);
    }
}
