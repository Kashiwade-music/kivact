//! Role: Paint and hit-test the pie and radial charts.

use super::model::{Frame, Hit, Target};
use super::polar::{disc, is_between, locate, polar, sector};
use crate::color::MUTED;
use kivact::draw::Draw;
use kivact::geometry::{Point, Size};

/// The inner radius of the innermost radial ring against the outer radius,
/// when the chart does not set it.
const RADIAL_INNER: f64 = 0.3;
/// The free share of a ring's band on each of its sides.
const RING_GAP: f64 = 0.1;

/// One slice or ring: the sector between two radii and two angles.
struct Sector {
    series: usize,
    inner: f64,
    outer: f64,
    start: f64,
    end: f64,
}

impl Sector {
    /// The point its tooltip stands beside: the middle of the sector.
    fn middle(&self, center: Point) -> Point {
        polar(
            center,
            (self.inner + self.outer) / 2.0,
            (self.start + self.end) / 2.0,
        )
    }

    fn contains(&self, distance: f64, angle: f64) -> bool {
        distance >= self.inner
            && distance <= self.outer
            && self.start != self.end
            && is_between(angle, self.start, self.end)
    }

    fn paint(&self, d: &mut Draw, center: Point, f: &Frame) {
        if self.start != self.end {
            let shape = sector(center, self.inner, self.outer, self.start, self.end);
            d.fill_path(&shape, f.color(self.series));
        }
    }
}

/// The slices, one after the other. `reveal` is how far each one has opened.
fn slices(radius: f64, f: &Frame, reveal: f64) -> Vec<Sector> {
    let totals = f.totals();
    let sum: f64 = totals.iter().sum();
    let sweep = if sum > 0.0 {
        (f.end_angle - f.start_angle) * reveal / sum
    } else {
        0.0
    };
    let mut start = f.start_angle;
    totals
        .iter()
        .enumerate()
        .map(|(series, total)| {
            let from = start;
            start += total * sweep;
            Sector {
                series,
                inner: f.inner_radius.unwrap_or(0.0),
                outer: radius,
                start: from,
                end: start,
            }
        })
        .collect()
}

/// The rings from the inside out; the largest series fills the whole angle.
fn rings(radius: f64, f: &Frame, reveal: f64) -> Vec<Sector> {
    let totals = f.totals();
    let largest = totals.iter().copied().fold(0.0, f64::max);
    let inner = f.inner_radius.unwrap_or(radius * RADIAL_INNER).min(radius);
    let band = (radius - inner) / totals.len().max(1) as f64;
    totals
        .iter()
        .enumerate()
        .map(|(series, total)| {
            let share = if largest > 0.0 { total / largest } else { 0.0 };
            let near = inner + band * series as f64;
            Sector {
                series,
                inner: near + band * RING_GAP,
                outer: near + band * (1.0 - RING_GAP),
                start: f.start_angle,
                end: f.start_angle + (f.end_angle - f.start_angle) * share * reveal,
            }
        })
        .collect()
}

pub(super) fn paint_pie(d: &mut Draw, size: Size, f: &Frame) {
    let (center, radius) = disc(size, f);
    for slice in slices(radius, f, f.reveal) {
        slice.paint(d, center, f);
    }
}

pub(super) fn paint_radial(d: &mut Draw, size: Size, f: &Frame) {
    let (center, radius) = disc(size, f);
    for ring in rings(radius, f, f.reveal) {
        let track = match f.track_width {
            Some(width) => {
                let middle = (ring.inner + ring.outer) / 2.0;
                let inner = (middle - width / 2.0).max(0.0);
                sector(center, inner, middle + width / 2.0, 0.0, 360.0)
            }
            None => sector(center, ring.inner, ring.outer, f.start_angle, f.end_angle),
        };
        d.fill_path(&track, MUTED);
        ring.paint(d, center, f);
    }
}

fn target(sector: &Sector, center: Point, f: &Frame) -> Target {
    let value = f.totals()[sector.series];
    let hit = Hit {
        index: sector.series,
        title: None,
        values: vec![(sector.series, value)],
    };
    (hit, sector.middle(center))
}

fn at(sectors: &[Sector], center: Point, f: &Frame, at: Point) -> Option<Target> {
    let (distance, angle) = locate(center, at);
    sectors
        .iter()
        .find(|sector| sector.contains(distance, angle))
        .map(|sector| target(sector, center, f))
}

pub(super) fn pie_at(size: Size, f: &Frame, point: Point) -> Option<Target> {
    let (center, radius) = disc(size, f);
    at(&slices(radius, f, 1.0), center, f, point)
}

pub(super) fn radial_at(size: Size, f: &Frame, point: Point) -> Option<Target> {
    let (center, radius) = disc(size, f);
    at(&rings(radius, f, 1.0), center, f, point)
}

pub(super) fn pie_index(size: Size, f: &Frame, index: usize) -> Option<Target> {
    let (center, radius) = disc(size, f);
    slices(radius, f, 1.0)
        .get(index)
        .map(|slice| target(slice, center, f))
}

pub(super) fn radial_index(size: Size, f: &Frame, index: usize) -> Option<Target> {
    let (center, radius) = disc(size, f);
    rings(radius, f, 1.0)
        .get(index)
        .map(|ring| target(ring, center, f))
}
