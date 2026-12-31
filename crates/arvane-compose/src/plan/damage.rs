//! Role: Chunk rasters and window damage: which chunks and rectangles change.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};
use std::rc::Rc;
use std::sync::Arc;

use arvane_protocol::{LayerKey, PixelRect, RenderCmd, RenderScene};
use kivact_types::Matrix4;
use kivact_types::geometry::{Point, Rect};

use super::bounds::{mapped_bounds, scene_bounds};
use super::builder::Builder;
use super::frame::{PX_EPSILON, area, ceil_px, floor_px};
use super::hash;
use super::ops::{ChunkTask, Damage, Grid, PlanError, Redraw};
use crate::cache::{ChunkKey, ChunkRecord, ChunkRole, Indexed, LayerRecord, Nest, Reach};

/// How far a chunk's diff searches for a command that moved.
const SEARCH: usize = 64;
/// The most clusters damage or a chunk's drawn area is kept as.
const MAX_CLUSTERS: usize = 16;
/// The cell, in px, a content chunk's grid snaps out to.
const CHUNK_CELL_PX: u32 = 64;

/// The px rectangle of `r` in a grid of px, clipped to `size`; None when nothing is left.
fn clip_px(r: Rect, origin: Point, scale: f64, size: (u32, u32)) -> Option<PixelRect> {
    let (w, h) = (f64::from(size.0), f64::from(size.1));
    let x0 = floor_px((r.x - origin.x) * scale).max(0.0);
    let y0 = floor_px((r.y - origin.y) * scale).max(0.0);
    let x1 = ceil_px((r.right() - origin.x) * scale).min(w);
    let y1 = ceil_px((r.bottom() - origin.y) * scale).min(h);
    if !(x1 > x0 && y1 > y0) {
        return None;
    }
    Some(PixelRect {
        x: x0 as u32,
        y: y0 as u32,
        width: (x1 - x0) as u32,
        height: (y1 - y0) as u32,
    })
}

/// The layer-space rectangle of a chunk px rectangle.
fn layer_rect(r: PixelRect, grid: Grid) -> Rect {
    Rect::new(
        grid.origin.x + f64::from(r.x) / grid.scale,
        grid.origin.y + f64::from(r.y) / grid.scale,
        f64::from(r.width) / grid.scale,
        f64::from(r.height) / grid.scale,
    )
}

/// The smallest px rectangle holding every rectangle of `rects`.
pub(crate) fn union_px(rects: &[PixelRect]) -> Option<PixelRect> {
    let first = rects.first()?;
    let (mut x0, mut y0, mut x1, mut y1) = (
        first.x,
        first.y,
        first.x + first.width,
        first.y + first.height,
    );
    for r in &rects[1..] {
        x0 = x0.min(r.x);
        y0 = y0.min(r.y);
        x1 = x1.max(r.x + r.width);
        y1 = y1.max(r.y + r.height);
    }
    Some(PixelRect {
        x: x0,
        y: y0,
        width: x1 - x0,
        height: y1 - y0,
    })
}

/// Whether two px rectangles are one change: their union is at most 1.5 times their two areas.
fn near(a: PixelRect, b: PixelRect) -> bool {
    let u = union_px(&[a, b]).expect("two rects");
    2 * area(&u) <= 3 * (area(&a) + area(&b))
}

/// The px rectangle of `x0..x1` by `y0..y1`; None when it is empty.
fn span(x0: u32, x1: u32, y0: u32, y1: u32) -> Option<PixelRect> {
    (x1 > x0 && y1 > y0).then(|| PixelRect {
        x: x0,
        y: y0,
        width: x1 - x0,
        height: y1 - y0,
    })
}

/// The parts of `r` outside `c`: the band above `c`, the band below it (both the full width of
/// `r`), then the parts left and right of `c` in the rows `c` covers. `r` itself when they do not
/// overlap. Empty parts are dropped.
fn minus(r: PixelRect, c: PixelRect) -> Vec<PixelRect> {
    let (r_right, r_bottom) = (r.x + r.width, r.y + r.height);
    let (c_right, c_bottom) = (c.x + c.width, c.y + c.height);
    if !(r.x < c_right && c.x < r_right && r.y < c_bottom && c.y < r_bottom) {
        return vec![r];
    }
    let (top, bottom) = (r.y.max(c.y), r_bottom.min(c_bottom));
    [
        span(r.x, r_right, r.y, c.y),
        span(r.x, r_right, c_bottom, r_bottom),
        span(r.x, c.x, top, bottom),
        span(c_right, r_right, top, bottom),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The parts of `rects` outside every rect of `cut` (pairwise disjoint when `rects` are).
fn subtract_all(rects: Vec<PixelRect>, cut: &[PixelRect]) -> Vec<PixelRect> {
    cut.iter().fold(rects, |rects, c| {
        rects.into_iter().flat_map(|r| minus(r, *c)).collect()
    })
}

/// Replace cluster `i` by its union with cluster `j`, and drop `j`.
fn join(clusters: &mut Vec<PixelRect>, i: usize, j: usize) {
    clusters[i] = union_px(&[clusters[i], clusters[j]]).expect("two rects");
    clusters.swap_remove(j);
}

/// Replace two near clusters by their union until no two clusters are near.
fn merge_near(clusters: &mut Vec<PixelRect>) {
    while let Some((i, j)) = pairs(clusters.len()).find(|&(i, j)| near(clusters[i], clusters[j])) {
        join(clusters, i, j);
    }
}

/// Replace the two clusters whose union adds the least area by that union.
fn merge_cheapest(clusters: &mut Vec<PixelRect>) {
    let added = |&(i, j): &(usize, usize)| {
        let (a, b) = (clusters[i], clusters[j]);
        let union = union_px(&[a, b]).expect("two rects");
        // Two that overlap can add less than nothing.
        i128::from(area(&union)) - i128::from(area(&a)) - i128::from(area(&b))
    };
    if let Some((i, j)) = pairs(clusters.len()).min_by_key(added) {
        join(clusters, i, j);
    }
}

/// The index pairs `i < j` of `len` clusters.
fn pairs(len: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..len).flat_map(move |i| (i + 1..len).map(move |j| (i, j)))
}

/// Rectangles grouped into at most `MAX_CLUSTERS` disjoint clusters of nearby changes: two merge
/// when their union is at most 1.5 times their two areas, and past `MAX_CLUSTERS` the two whose
/// union adds the least area do. Overlapping clusters that do not merge are cut into disjoint
/// pieces; when that makes too many pieces, the two cheapest clusters merge first.
fn cluster(rects: Vec<PixelRect>) -> Vec<PixelRect> {
    let mut clusters: Vec<PixelRect> = Vec::with_capacity(MAX_CLUSTERS + 1);
    for rect in rects {
        match clusters.iter().position(|c| near(*c, rect)) {
            Some(i) => clusters[i] = union_px(&[clusters[i], rect]).expect("two rects"),
            None => clusters.push(rect),
        }
        if clusters.len() > MAX_CLUSTERS {
            merge_near(&mut clusters);
        }
        if clusters.len() > MAX_CLUSTERS {
            merge_cheapest(&mut clusters);
        }
    }
    loop {
        merge_near(&mut clusters);
        match disjoint_pieces(&clusters) {
            Some(pieces) => return pieces,
            None => merge_cheapest(&mut clusters),
        }
    }
}

/// The union of `clusters` as disjoint pieces; `None` when it takes more than `MAX_CLUSTERS`.
fn disjoint_pieces(clusters: &[PixelRect]) -> Option<Vec<PixelRect>> {
    let mut pieces: Vec<PixelRect> = Vec::with_capacity(clusters.len());
    for c in clusters {
        let parts = subtract_all(vec![*c], &pieces);
        pieces.extend(parts);
        if pieces.len() > MAX_CLUSTERS {
            return None;
        }
    }
    Some(pieces)
}

/// The rectangles of the commands of `index` that draw, in chunk px.
fn draws(index: &[Indexed]) -> Vec<PixelRect> {
    index
        .iter()
        .filter_map(|entry| match entry.reach {
            Reach::Draws(rect) => Some(rect),
            Reach::Opens(_) | Reach::Nothing => None,
        })
        .collect()
}

/// The cell of a chunk grid of `size` px that `draws` cover: their union, its left and top edges rounded down and its right and bottom edges rounded up to `CHUNK_CELL_PX`, kept inside the grid; `None` when nothing draws.
fn content_cell(draws: &[PixelRect], size: (u32, u32)) -> Option<PixelRect> {
    let union = union_px(draws)?;
    let cell = CHUNK_CELL_PX;
    let x0 = union.x / cell * cell;
    let y0 = union.y / cell * cell;
    let x1 = ((union.x + union.width).div_ceil(cell) * cell).min(size.0);
    let y1 = ((union.y + union.height).div_ceil(cell) * cell).min(size.1);
    Some(PixelRect {
        x: x0,
        y: y0,
        width: x1 - x0,
        height: y1 - y0,
    })
}

/// The part of `r` (layer grid px) inside `cell` (layer grid px), in the cell's px; `None` when none is left.
fn cut(r: PixelRect, cell: PixelRect) -> Option<PixelRect> {
    let x0 = r.x.max(cell.x);
    let y0 = r.y.max(cell.y);
    let x1 = (r.x + r.width).min(cell.x + cell.width);
    let y1 = (r.y + r.height).min(cell.y + cell.height);
    if x1 > x0 && y1 > y0 {
        Some(PixelRect {
            x: x0 - cell.x,
            y: y0 - cell.y,
            width: x1 - x0,
            height: y1 - y0,
        })
    } else {
        None
    }
}

/// The parts of `drawn` (layer grid px) inside `cell`, in the cell's px.
fn parts_of(drawn: &[PixelRect], cell: PixelRect) -> Vec<PixelRect> {
    drawn.iter().filter_map(|r| cut(*r, cell)).collect()
}

/// The redraw of a whole chunk with `cell`: the clusters it draws when it has them (a content
/// chunk, whose `drawn` is not empty), else the whole cell.
fn whole_redraw(drawn: &[PixelRect], cell: PixelRect) -> Redraw {
    if drawn.is_empty() {
        Redraw::All
    } else {
        Redraw::Fresh(parts_of(drawn, cell))
    }
}

/// The cell a chunk covers and the clusters it draws, in its grid's px. A content chunk covers the
/// cell its commands reach and draws the clusters of them; another chunk covers its whole grid and
/// draws no clusters.
fn coverage(index: &[Indexed], grid: Grid, content: bool) -> (Option<PixelRect>, Vec<PixelRect>) {
    if !content {
        let whole = PixelRect {
            x: 0,
            y: 0,
            width: grid.size.0,
            height: grid.size.1,
        };
        return (Some(whole), Vec::new());
    }
    let rects = draws(index);
    (content_cell(&rects, grid.size), cluster(rects))
}

/// How the grid of a chunk lies over the grid it had: at the same scale and moved by whole pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shift {
    /// Px of the grid now → px of the grid before.
    by: (i64, i64),
    /// The part of the grid now that the grid before covered too.
    common: PixelRect,
}

impl Shift {
    /// The shift of `grid` from the grid of `prev`; `None` when their pixels do not line up or
    /// they share none.
    fn of(prev: &ChunkRecord, grid: Grid) -> Option<Shift> {
        let whole = |now: f64, before: f64| {
            let px = (now - before) * grid.scale;
            let near = (px - px.round()).abs() <= PX_EPSILON && px.abs() <= f64::from(i32::MAX);
            near.then_some(px.round() as i64)
        };
        if prev.scale != grid.scale {
            return None;
        }
        let by = (
            whole(grid.origin.x, prev.origin.x)?,
            whole(grid.origin.y, prev.origin.y)?,
        );
        let now = PixelRect {
            x: 0,
            y: 0,
            width: grid.size.0,
            height: grid.size.1,
        };
        let before = PixelRect {
            width: prev.size.0,
            height: prev.size.1,
            ..now
        };
        let common = shifted(before, by, now)?;
        Some(Shift { by, common })
    }

    /// Whether the grid is the one the chunk had.
    fn is_none(&self, prev: &ChunkRecord, grid: Grid) -> bool {
        self.by == (0, 0) && prev.size == grid.size
    }

    /// The rectangles that changed between the index of the grid before and the one now (px of the
    /// grid now), in the part both cover. What draws only outside that part is not compared: a
    /// scene that is cut to the view gains and loses many commands there when it moves.
    fn changed(&self, before: &[Indexed], now: &[Indexed]) -> Vec<PixelRect> {
        let common = |index: &[Indexed], by| -> Vec<Indexed> {
            Indexed::landing(index, |rect| shifted(rect, by, self.common))
        };
        diff(&common(before, self.by), &common(now, (0, 0)))
    }
}

/// `r`, in the px of a grid, in the px of a grid that lies `by` further on, inside `inside`; `None`
/// when nothing of it is.
fn shifted(r: PixelRect, by: (i64, i64), inside: PixelRect) -> Option<PixelRect> {
    let along = |at: u32, len: u32, by: i64, from: u32, room: u32| {
        let start = (i64::from(at) - by).max(i64::from(from));
        let end = (i64::from(at) + i64::from(len) - by).min(i64::from(from) + i64::from(room));
        // Both lie in `inside`, whose px are `u32`.
        (start < end).then_some((start as u32, end as u32))
    };
    let (x0, x1) = along(r.x, r.width, by.0, inside.x, inside.width)?;
    let (y0, y1) = along(r.y, r.height, by.1, inside.y, inside.height)?;
    span(x0, x1, y0, y1)
}

/// What a chunk redraws when `changed` (layer grid px) changed and its grid lies `shift` from the
/// grid it had: nothing when its cell draws nothing new, else the changed and the newly covered
/// parts of the cell, over the pixels the chunk had.
fn redraw_of(
    changed: Vec<PixelRect>,
    shift: Shift,
    cell: Option<PixelRect>,
    prev_cell: Option<PixelRect>,
    drawn: &[PixelRect],
) -> Option<Redraw> {
    let cell = cell?;
    let Some(before) = prev_cell else {
        return Some(whole_redraw(drawn, cell));
    };
    let mut rects = changed;
    for new in minus(cell, shift.common) {
        if drawn.is_empty() {
            rects.push(new);
        } else {
            rects.extend(drawn.iter().filter_map(|d| shifted(*d, (0, 0), new)));
        }
    }
    let rects = parts_of(&cluster(rects), cell);
    let by = (
        i64::from(cell.x) + shift.by.0 - i64::from(before.x),
        i64::from(cell.y) + shift.by.1 - i64::from(before.y),
    );
    let was = (before.width, before.height);
    if by != (0, 0) || was != (cell.width, cell.height) {
        Some(Redraw::Moved { was, by, rects })
    } else {
        (!rects.is_empty()).then_some(Redraw::Rects(rects))
    }
}

/// The index entry of a command with its chunk px bounds.
fn indexed(command: &RenderCmd, hash: u64, clipped: Option<PixelRect>) -> Indexed {
    let reach = match (command, clipped) {
        (_, None) => Reach::Nothing,
        (RenderCmd::PushClip(_) | RenderCmd::PushTransform(_), Some(rect)) => Reach::Opens(rect),
        (RenderCmd::PushGroup(g), Some(rect)) if g.blur.is_none() => Reach::Opens(rect),
        (_, Some(rect)) => Reach::Draws(rect),
    };
    let nest = match command {
        RenderCmd::PushClip(_) | RenderCmd::PushTransform(_) | RenderCmd::PushGroup(_) => {
            Nest::Opens
        }
        RenderCmd::PopClip | RenderCmd::PopTransform | RenderCmd::PopGroup => Nest::Closes,
        _ => Nest::Flat,
    };
    Indexed { hash, reach, nest }
}

/// The hasher of keys that are hashes ([`hash::WordHash`]) already: it gives them back.
#[derive(Default)]
struct Hashed(u64);

impl Hasher for Hashed {
    fn write(&mut self, _: &[u8]) {
        unreachable!("invariant: the keys are u64");
    }

    fn write_u64(&mut self, hash: u64) {
        self.0 = hash;
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

/// Places by the hash of the command.
type Places = HashMap<u64, usize, BuildHasherDefault<Hashed>>;

/// Where in `index` each command from place `from` on stands last. Most commands of a picture in
/// motion stand in one of the two pictures only: they need no search.
fn last_places(index: &[Indexed], from: usize) -> Places {
    let hashes = index.iter().map(|command| command.hash).enumerate();
    hashes.skip(from).map(|(at, hash)| (hash, at)).collect()
}

/// The rectangles of a chunk's commands that changed between two indexes (old and new bounds).
fn diff(old: &[Indexed], new: &[Indexed]) -> Vec<PixelRect> {
    let head = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let tail_max = old.len().min(new.len()) - head;
    let tail = old
        .iter()
        .rev()
        .zip(new.iter().rev())
        .take(tail_max)
        .take_while(|(a, b)| a == b)
        .count();
    let (mut i, end_old) = (head, old.len() - tail);
    let (mut j, end_new) = (head, new.len() - tail);
    let (last_old, last_new) = (
        last_places(&old[..end_old], i),
        last_places(&new[..end_new], j),
    );
    let mut changed: Vec<PixelRect> = Vec::new();
    while i < end_old || j < end_new {
        if i < end_old && j < end_new {
            if old[i] == new[j] {
                i += 1;
                j += 1;
                continue;
            }
            // A deletion: the old command reappears further on in the new list.
            let deleted = last_old
                .get(&new[j].hash)
                .and_then(|&last| (i + 1..=last.min(i + SEARCH - 1)).find(|&k| old[k] == new[j]));
            if let Some(k) = deleted {
                changed.extend(old[i..k].iter().filter_map(Indexed::damage));
                i = k;
                continue;
            }
            // An insertion: the new command reappears further on in the old list.
            let inserted = last_new
                .get(&old[i].hash)
                .and_then(|&last| (j + 1..=last.min(j + SEARCH - 1)).find(|&k| new[k] == old[i]));
            if let Some(k) = inserted {
                changed.extend(new[j..k].iter().filter_map(Indexed::damage));
                j = k;
                continue;
            }
            changed.extend(old[i].damage());
            changed.extend(new[j].damage());
            i += 1;
            j += 1;
        } else if i < end_old {
            changed.extend(old[i].damage());
            i += 1;
        } else {
            changed.extend(new[j].damage());
            j += 1;
        }
    }
    cluster(changed)
}

/// Debug builds: a kept content version must mean the same commands.
fn check_version(
    scene: &RenderScene,
    prev: &ChunkRecord,
    grid: Grid,
    key: ChunkKey,
    version: u64,
) -> Result<(), PlanError> {
    let bounds = scene_bounds(scene)?;
    let mut retain = Vec::new();
    let index: Vec<Indexed> = hash::scene_hashes(scene, &mut retain)
        .into_iter()
        .zip(bounds)
        .zip(scene.iter())
        .map(|((h, b), command)| {
            indexed(
                command,
                h,
                b.and_then(|r| clip_px(r, grid.origin, grid.scale, grid.size)),
            )
        })
        .collect();
    assert!(
        prev.index[..] == index[..],
        "content_version {version} of {key:?} was kept though the layer's commands changed",
    );
    Ok(())
}

impl<'a> Builder<'a> {
    /// Index a chunk's scene, decide what of it redraws against the cache, and record it.
    ///
    /// `cache_it` is false for chunks of inline layers, which are always redrawn and never cached.
    /// `version` is the layer's content version for its content chunks, None otherwise.
    /// Returns the chunk's cell in the layer grid's px; None when it draws nothing.
    pub(super) fn chunk(
        &mut self,
        key: ChunkKey,
        scene: Cow<'a, RenderScene>,
        grid: Grid,
        to_win: &Matrix4,
        cache_it: bool,
        version: Option<u64>,
    ) -> Result<Option<PixelRect>, PlanError> {
        let cached = cache_it && self.cacheable();
        if let Some(prev) = self.keep_chunk(key, &scene, grid, cached, version)? {
            let cell = prev.cell;
            self.chunk_records.push((
                key,
                ChunkRecord {
                    frame: self.frame,
                    ..prev
                },
            ));
            return Ok(cell);
        }
        let bounds = scene_bounds(&scene)?;
        let hashed = match &scene {
            Cow::Borrowed(borrowed) => self.hashed(borrowed),
            Cow::Owned(owned) => Rc::new(hash::scene_hashed(owned)),
        };
        let index: Arc<[Indexed]> = hashed
            .hashes
            .iter()
            .copied()
            .zip(bounds)
            .zip(scene.iter())
            .map(|((h, b), command)| {
                let clipped = b.and_then(|r| clip_px(r, grid.origin, grid.scale, grid.size));
                indexed(command, h, clipped)
            })
            .collect();
        let content = version.is_some();
        let (cell, drawn) = coverage(&index, grid, content);
        let cache = self.cache;
        let prev = cache.chunk(&key).filter(|_| cached);
        // A content chunk new to the cache damages the places its clusters are drawn.
        if cached && content && prev.is_none() && cache.layer(&key.layer).is_some() {
            for rect in &drawn {
                self.damage
                    .extend(mapped_bounds(to_win, layer_rect(*rect, grid)));
            }
        }
        let redraw = self.redraw_chunk(prev, grid, to_win, &index, cell, &drawn);
        if let (Some(cell), Some(redraw)) = (cell, redraw) {
            let sub = grid.cell(cell);
            self.chunks.push(ChunkTask {
                key,
                scene,
                origin: sub.origin,
                scale: sub.scale,
                size: sub.size,
                offset: (cell.x, cell.y),
                redraw,
                index: Arc::clone(&index),
            });
        }
        if let Some(cell) = cell.filter(|_| content) {
            self.drawn_px.insert(key, parts_of(&drawn, cell));
        }
        if cached {
            self.chunk_records.push((
                key,
                ChunkRecord {
                    scale: grid.scale,
                    origin: grid.origin,
                    size: grid.size,
                    cell,
                    drawn,
                    index,
                    version,
                    frame: self.frame,
                    retain: hashed.retain.clone(),
                },
            ));
        } else {
            self.forgets.push(key);
        }
        Ok(cell)
    }

    /// What a chunk with `index`, `cell` and `drawn` redraws against its previous record `prev` (none
    /// when the cache keeps none), damaging the window where its pixels change.
    fn redraw_chunk(
        &mut self,
        prev: Option<&ChunkRecord>,
        grid: Grid,
        to_win: &Matrix4,
        index: &[Indexed],
        cell: Option<PixelRect>,
        drawn: &[PixelRect],
    ) -> Option<Redraw> {
        let Some(prev) = prev else {
            return cell.map(|c| whole_redraw(drawn, c));
        };
        let Some(shift) = Shift::of(prev, grid) else {
            self.damage.extend(mapped_bounds(to_win, grid.rect()));
            return cell.map(|c| whole_redraw(drawn, c));
        };
        let changed = shift.changed(&prev.index, index);
        if shift.is_none(prev, grid) {
            for rect in &changed {
                self.damage
                    .extend(mapped_bounds(to_win, layer_rect(*rect, grid)));
            }
        } else {
            self.damage.extend(mapped_bounds(to_win, grid.rect()));
        }
        redraw_of(changed, shift, cell, prev.cell, drawn)
    }

    /// The previous record of a content chunk whose layer has the same content
    /// version and grid, when it is kept: nothing is hashed, diffed or drawn.
    fn keep_chunk(
        &mut self,
        key: ChunkKey,
        scene: &RenderScene,
        grid: Grid,
        cached: bool,
        version: Option<u64>,
    ) -> Result<Option<ChunkRecord>, PlanError> {
        let cache = self.cache;
        let Some(version) = version else {
            return Ok(None);
        };
        let Some(prev) = cache.chunk(&key).filter(|_| cached) else {
            return Ok(None);
        };
        if prev.version != Some(version)
            || prev.scale != grid.scale
            || prev.origin.x != grid.origin.x
            || prev.origin.y != grid.origin.y
            || prev.size != grid.size
        {
            return Ok(None);
        }
        if cfg!(debug_assertions) {
            check_version(scene, prev, grid, key, version)?;
        }
        if let Some(cell) = prev.cell {
            self.drawn_px.insert(key, parts_of(&prev.drawn, cell));
        }
        Ok(Some(prev.clone()))
    }

    /// The output's damage this frame, from the records and the changes of the frame.
    pub(super) fn finish_damage(&mut self) -> Damage {
        let cache = self.cache;
        // After a resize, `invalidate()` or a failed frame, the whole output is redrawn.
        let crate::cache::Records::Kept { chunks, layers } = &cache.records else {
            return Damage::Full;
        };
        // A layer recorded last frame and not this frame vanished: its old place changes.
        for (key, prev) in layers {
            if !self.seen.contains(key) {
                self.damage.extend(prev.window_bounds);
            }
        }
        // A content chunk drawn last frame and not this frame vanished: its clusters change where its layer is placed now.
        let now: HashSet<ChunkKey> = self.chunk_records.iter().map(|(k, _)| *k).collect();
        let placed: HashMap<LayerKey, Matrix4> = self
            .layer_records
            .iter()
            .map(|(k, r)| (*k, r.to_win))
            .collect();
        for (key, prev) in chunks {
            let vanished = prev.frame + 1 == self.frame
                && matches!(key.role, ChunkRole::Content(_))
                && !self.reused_chunks.contains(&key.layer)
                && !now.contains(key);
            if let Some(map) = placed.get(&key.layer).filter(|_| vanished) {
                let grid = Grid {
                    origin: prev.origin,
                    scale: prev.scale,
                    size: prev.size,
                };
                for rect in &prev.drawn {
                    self.damage
                        .extend(mapped_bounds(map, layer_rect(*rect, grid)));
                }
            }
        }
        // A backdrop redraws when what it covers changes (fixed point: a backdrop's damage can reach another).
        let mut added = vec![false; self.backdrops.len()];
        loop {
            let mut grew = false;
            for (&bounds, done) in self.backdrops.iter().zip(added.iter_mut()) {
                if !*done && self.damage.iter().any(|d| d.intersects(bounds)) {
                    *done = true;
                    self.damage.push(bounds);
                    grew = true;
                }
            }
            if !grew {
                break;
            }
        }
        let rects: Vec<PixelRect> = self
            .damage
            .iter()
            .filter_map(|d| clip_px(*d, Point::new(0.0, 0.0), 1.0, self.window))
            .collect();
        let rects = cluster(rects);
        // The clusters are disjoint: they cover the window when their areas add up to its own.
        let window_area = u64::from(self.window.0) * u64::from(self.window.1);
        if rects.iter().map(area).sum::<u64>() == window_area {
            Damage::Full
        } else {
            Damage::Rects(rects)
        }
    }

    /// Carry the records and chunks of reused surfaces' layers into this frame.
    pub(super) fn carry_reused(&mut self) {
        let cache = self.cache;
        let frame = self.frame;
        let crate::cache::Records::Kept { chunks, layers } = &cache.records else {
            return;
        };
        for key in &self.reused {
            if let Some(prev) = layers.get(key) {
                let record = LayerRecord {
                    frame,
                    ..prev.clone()
                };
                self.layer_records.push((*key, record));
            }
        }
        for (key, prev) in chunks {
            if self.reused_chunks.contains(&key.layer) {
                let record = ChunkRecord {
                    frame,
                    ..prev.clone()
                };
                self.chunk_records.push((*key, record));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    //! Role: Tests of what changed between two pictures and the clusters it is cut into.
    use super::*;

    /// A rect of `x, y, width, height`.
    fn px(x: u32, y: u32, width: u32, height: u32) -> PixelRect {
        PixelRect {
            x,
            y,
            width,
            height,
        }
    }

    /// Whether no two rects share a pixel.
    fn disjoint(rects: &[PixelRect]) -> bool {
        rects.iter().enumerate().all(|(i, a)| {
            rects[i + 1..].iter().all(|b| {
                a.x + a.width <= b.x
                    || b.x + b.width <= a.x
                    || a.y + a.height <= b.y
                    || b.y + b.height <= a.y
            })
        })
    }

    /// Two rects that overlap by a few px and are not near stay apart, as disjoint pieces of their union.
    #[test]
    fn overlapping_far_rects_become_disjoint_pieces() {
        let pieces = cluster(vec![px(600, 0, 200, 580), px(0, 575, 800, 25)]);
        assert_eq!(pieces.len(), 3, "the panel and the bar merged: {pieces:?}");
        assert!(disjoint(&pieces), "the pieces overlap: {pieces:?}");
        assert_eq!(
            pieces.iter().map(area).sum::<u64>(),
            135_000,
            "the pieces do not cover the union exactly"
        );
    }

    /// Two columns of 200 changes, none near the next, stay narrow columns: the area between
    /// them is not damaged, and each change is inside one piece.
    #[test]
    fn many_far_changes_stay_bounded_clusters() {
        let changes: Vec<PixelRect> = (0..200)
            .flat_map(|i| [px(10, i * 20, 4, 5), px(900, i * 20, 4, 5)])
            .collect();
        let pieces = cluster(changes.clone());
        assert!(pieces.len() <= MAX_CLUSTERS, "too many pieces: {pieces:?}");
        assert!(disjoint(&pieces), "the pieces overlap: {pieces:?}");
        let covered = |r: &PixelRect| {
            pieces.iter().any(|p| {
                p.x <= r.x
                    && p.y <= r.y
                    && p.x + p.width >= r.x + r.width
                    && p.y + p.height >= r.y + r.height
            })
        };
        assert!(
            changes.iter().all(covered),
            "a change is not covered: {pieces:?}"
        );
        let total: u64 = pieces.iter().map(area).sum();
        assert!(
            total <= 2 * 4 * 4000,
            "the space between the columns is damaged: {pieces:?}"
        );
    }

    /// Crossing lines that cut each other into more than 16 pieces merge until they do not.
    #[test]
    fn too_many_pieces_are_capped() {
        let mut rects: Vec<PixelRect> = (1..=4).map(|i| px(0, i * 100, 800, 1)).collect();
        rects.extend((0..4).map(|i| px(100 + i * 200, 0, 1, 600)));
        let pieces = cluster(rects);
        assert!(
            pieces.len() <= MAX_CLUSTERS,
            "the pieces were not capped: {pieces:?}"
        );
        assert!(disjoint(&pieces), "the pieces overlap: {pieces:?}");
    }

    /// A command that draws alone in its column of a picture.
    fn command(hash: u64) -> Indexed {
        Indexed {
            hash,
            reach: Reach::Draws(px(100 * hash as u32, 0, 1, 1)),
            nest: Nest::Flat,
        }
    }

    /// The columns that differ between two pictures of the commands `old` and `new`.
    fn columns(old: &[u64], new: &[u64]) -> Vec<u32> {
        let index =
            |hashes: &[u64]| -> Vec<Indexed> { hashes.iter().map(|h| command(*h)).collect() };
        let changed = diff(&index(old), &index(new));
        let mut columns: Vec<u32> = changed
            .iter()
            .flat_map(|r| (r.x / 100)..=((r.x + r.width - 1) / 100))
            .collect();
        columns.sort_unstable();
        columns.dedup();
        columns
    }

    #[test]
    fn a_diff_finds_what_was_added_removed_and_replaced() {
        assert_eq!(columns(&[1, 2, 3], &[1, 2, 3]), []);
        assert_eq!(columns(&[1, 9, 2, 3], &[1, 2, 3]), [9], "removed");
        assert_eq!(columns(&[1, 2, 3], &[1, 9, 2, 3]), [9], "added");
        assert_eq!(columns(&[1, 2, 3], &[1, 9, 3]), [2, 9], "replaced");
        assert_eq!(
            columns(&[1, 5, 2, 6, 3], &[1, 2, 7, 3]),
            [5, 6, 7],
            "removed before one that stays, and replaced"
        );
        assert_eq!(
            columns(&[1, 1, 2, 1], &[1, 2, 1]),
            [1],
            "one of several alike"
        );
    }
}
