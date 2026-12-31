//! Role: Executes ops that follow each other into one target, in bands of rows.
//!
//! Each op reads chunks or other targets and touches a pixel of its own target only, so the rows
//! may go in any order. A band small enough for the cache is written by every op before the next
//! one is: the pixels of a large window are not fetched again for each layer over them.

use std::ops::Range;

use arvane_protocol::PixelRect;
use kivact_types::gpu::ExternalFrame;

use super::draw::{Chunks, Painting, missing_chunk};
use super::surface::Pixmap;
use crate::RenderError;
use crate::plan::Op;

/// The bytes of the target in a band: with as much of a layer, less than the cache of a core.
const BAND_BYTES: usize = 128 * 1024;

/// Whether `b` goes in one pass with `a`: both are copies or draws into one target.
pub(super) fn together(a: &Op<'_>, b: &Op<'_>) -> bool {
    let target = |op: &Op<'_>| match op {
        Op::Copy { target, .. } => Some(*target),
        Op::Draw(draw) => Some(draw.target),
        Op::Clear { .. }
        | Op::Filter { .. }
        | Op::Mask { .. }
        | Op::Clip { .. }
        | Op::Shader(_) => None,
    };
    target(a).is_some_and(|written| target(b) == Some(written))
}

/// A copy or a draw with what it reads looked up.
enum Step<'a> {
    Copy {
        source: &'a Pixmap,
        offset: (i64, i64),
        rects: &'a [PixelRect],
    },
    Draw(Painting<'a>),
}

impl Step<'_> {
    /// The rows of the target the step may write.
    fn rows(&self) -> Range<u32> {
        match self {
            Self::Copy { rects, .. } => hull(rects.iter().map(|r| r.y..r.y + r.height)),
            Self::Draw(painting) => hull(painting.spans().iter().map(|&(_, _, y0, y1)| y0..y1)),
        }
    }

    /// Writes the rows `rows` of the step into `dst`.
    fn run(&self, dst: &mut Pixmap, rows: &Range<u32>) {
        match self {
            Self::Copy {
                source,
                offset,
                rects,
            } => dst.copy_rects_from(source, *offset, rects.iter().map(|r| in_rows(r, rows))),
            Self::Draw(painting) => painting.paint(dst, rows),
        }
    }
}

/// The rows from the first to the last of `parts`.
fn hull(parts: impl Iterator<Item = Range<u32>>) -> Range<u32> {
    parts
        .filter(|rows| !rows.is_empty())
        .reduce(|a, b| a.start.min(b.start)..a.end.max(b.end))
        .unwrap_or(0..0)
}

/// The part of `r` in `rows`; empty when nothing of it is.
fn in_rows(r: &PixelRect, rows: &Range<u32>) -> PixelRect {
    let y = r.y.max(rows.start);
    PixelRect {
        y,
        height: (r.y + r.height).min(rows.end).saturating_sub(y),
        ..*r
    }
}

/// Executes `ops`, copies and draws into `target` ([`together`]), in order.
pub(super) fn run(
    target: u32,
    ops: &[Op<'_>],
    targets: &mut [Pixmap],
    chunks: &Chunks,
    missed: &mut Vec<ExternalFrame>,
) -> Result<(), RenderError> {
    let mut dst = std::mem::take(&mut targets[target as usize]);
    let mut steps = Vec::with_capacity(ops.len());
    for op in ops {
        match op {
            Op::Copy {
                source,
                offset,
                rects,
                ..
            } => steps.push(Step::Copy {
                source: chunks.get(source).ok_or_else(|| missing_chunk(*source))?,
                offset: *offset,
                rects,
            }),
            Op::Draw(draw) => {
                steps.extend(
                    Painting::of(draw, dst.size(), targets, chunks, missed)?.map(Step::Draw),
                );
            }
            _ => unreachable!("invariant: a pass holds copies and draws only"),
        }
    }
    let (width, height) = dst.size();
    let band = (BAND_BYTES / (width.max(1) as usize * 4)).max(1) as u32;
    let rows = hull(steps.iter().map(Step::rows));
    for start in (rows.start..rows.end.min(height)).step_by(band as usize) {
        let rows = start..start.saturating_add(band);
        for step in &steps {
            step.run(&mut dst, &rows);
        }
    }
    drop(steps);
    targets[target as usize] = dst;
    Ok(())
}
