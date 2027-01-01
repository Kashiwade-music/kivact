//! Role: Executes a DrawOp: samples, applies coverage and blends into its target.

use std::collections::HashMap;
use std::ops::Range;

use arvane_protocol::PixelRect;
use kivact_types::Composite;
use kivact_types::geometry::{Point, Rect};
use kivact_types::geometry3d::Projective;
use kivact_types::gpu::ExternalFrame;
use kivact_types::pixel::{BlendMode, Pixels};

use super::blend::combine;
use super::surface::{Pixmap, Premul, Texels, sample_bilinear, sample_nearest};
use crate::RenderError;
use crate::cache::ChunkKey;
use crate::plan::{Cover, DrawOp, Sampling, Scissor, Source, integer_translation, pixel_rect};

/// The chunks of the frame (this frame's and the kept ones), by key.
pub(crate) type Chunks = HashMap<ChunkKey, Pixmap>;

/// Premultiplied-alpha pixels read as texels, within an optional source rectangle.
pub(crate) struct Premultiplied<'a> {
    /// The pixels.
    pixels: &'a Pixels,
    /// The source rectangle in image px; None for all of the image.
    source: Option<Rect>,
}

impl Texels for Premultiplied<'_> {
    fn texel(&self, x: i64, y: i64) -> Premul {
        let inside_image = x >= 0
            && y >= 0
            && x < i64::from(self.pixels.width)
            && y < i64::from(self.pixels.height);
        let inside_source = self.source.is_none_or(|r| {
            (x as f64) >= r.x
                && (y as f64) >= r.y
                && (x as f64) < r.right()
                && (y as f64) < r.bottom()
        });
        if !inside_image || !inside_source {
            return [0.0; 4];
        }
        let i = (y as usize * self.pixels.width as usize + x as usize) * 4;
        let p = &self.pixels.rgba[i..i + 4];
        [
            f32::from(p[0]) / 255.0,
            f32::from(p[1]) / 255.0,
            f32::from(p[2]) / 255.0,
            f32::from(p[3]) / 255.0,
        ]
    }
}

/// The pixels a draw reads.
enum Texture<'a> {
    /// A premultiplied pixmap (a chunk or a target).
    Premul(&'a Pixmap),
    /// Premultiplied-alpha pixels.
    Premultiplied(Premultiplied<'a>),
}

impl Texture<'_> {
    /// The premultiplied color at `p` in the texture's space, sampled nearest or bilinear.
    fn sample(&self, p: Point, nearest: bool) -> Premul {
        match self {
            Texture::Premul(pixmap) => sample_with(*pixmap, p, nearest),
            Texture::Premultiplied(pixels) => sample_with(pixels, p, nearest),
        }
    }
}

/// Samples `t` at `p`, nearest or bilinear.
fn sample_with<T: Texels + ?Sized>(t: &T, p: Point, nearest: bool) -> Premul {
    if nearest {
        sample_nearest(t, p)
    } else {
        sample_bilinear(t, p)
    }
}

/// A convex polygon's coverage of pixel centers.
pub(crate) struct Shape<'a> {
    /// The vertices in the plan's order.
    points: &'a [Point],
    /// +1 when the vertices run counter-clockwise (interior on the left), −1 otherwise.
    sign: f64,
    /// Whether each edge is a BSP split edge (top-left rule instead of antialiasing).
    split: Vec<bool>,
}

impl<'a> Shape<'a> {
    /// The shape of `points` with the `split_edges` (edge i joins point i and point i + 1).
    /// None for a polygon with fewer than three vertices or no area.
    pub(crate) fn new(points: &'a [Point], split_edges: &[usize]) -> Option<Shape<'a>> {
        let n = points.len();
        if n < 3 {
            return None;
        }
        let area2: f64 = (0..n)
            .map(|i| {
                let (a, b) = (points[i], points[(i + 1) % n]);
                a.x * b.y - b.x * a.y
            })
            .sum();
        if area2 == 0.0 {
            return None;
        }
        let mut split = vec![false; n];
        for &e in split_edges {
            if let Some(s) = split.get_mut(e) {
                *s = true;
            }
        }
        Some(Shape {
            points,
            sign: if area2 > 0.0 { 1.0 } else { -1.0 },
            split,
        })
    }

    /// The pixel rectangle `[x0, x1) × [y0, y1)` that can hold coverage, clipped to `w` × `h`.
    pub(crate) fn pixel_bounds(&self, w: u32, h: u32) -> (u32, u32, u32, u32) {
        let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for p in self.points {
            x0 = x0.min(p.x);
            y0 = y0.min(p.y);
            x1 = x1.max(p.x);
            y1 = y1.max(p.y);
        }
        let clamp = |v: f64, max: u32| (v.floor().max(0.0) as u32).min(max);
        let ceil = |v: f64, max: u32| (v.ceil().max(0.0) as u32).min(max);
        (clamp(x0, w), clamp(y0, h), ceil(x1, w), ceil(y1, h))
    }

    /// The coverage of the pixel center `p`: the clamped minimum inward distance plus 1/2, or the top-left rule on split edges.
    pub(crate) fn coverage(&self, p: Point) -> f64 {
        let n = self.points.len();
        let mut min_d = f64::INFINITY;
        for i in 0..n {
            let (a, b) = (self.points[i], self.points[(i + 1) % n]);
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let len = dx.hypot(dy);
            if len == 0.0 {
                continue;
            }
            let cross = dx * (p.y - a.y) - dy * (p.x - a.x);
            let d = self.sign * cross / len;
            if !self.split[i] {
                min_d = min_d.min(d);
                continue;
            }
            // Inward normal: (−dy, dx) scaled by the winding sign.
            let normal = (-dy * self.sign, dx * self.sign);
            let top = dy == 0.0 && normal.1 > 0.0;
            let left = dx == 0.0 && normal.0 > 0.0;
            if d < 0.0 || (d == 0.0 && !(top || left)) {
                return 0.0;
            }
        }
        if min_d.is_infinite() {
            return 1.0;
        }
        (0.5 + min_d).clamp(0.0, 1.0)
    }
}

/// A draw with what it reads looked up: it paints any rows of its target.
pub(crate) struct Painting<'a> {
    /// The draw.
    op: &'a DrawOp<'a>,
    /// The rectangles of the target it covers.
    spans: Vec<Span>,
    /// How it reads its texture.
    reads: Reads<'a>,
}

/// How a draw reads its texture.
enum Reads<'a> {
    /// The pixels of `src` moved by whole pixels (target px to `src` px) into a pixel-aligned
    /// rectangle, the common case of a cached chunk: integer source-over per row.
    Rows { src: &'a Pixmap, by: (i64, i64) },
    /// Any other texture, sampled at every covered pixel.
    Sampled {
        shape: Shape<'a>,
        texture: Texture<'a>,
        map: Projective,
        cover: Option<&'a Pixmap>,
    },
}

impl<'a> Painting<'a> {
    /// `op` into a target of `size`, reading the other targets and the chunks; `None` when it
    /// draws nothing.
    pub(crate) fn of(
        op: &'a DrawOp<'a>,
        size: (u32, u32),
        targets: &'a [Pixmap],
        chunks: &'a Chunks,
        missed: &mut Vec<ExternalFrame>,
    ) -> Result<Option<Painting<'a>>, RenderError> {
        let Some(shape) = Shape::new(&op.polygon.points, &op.split_edges) else {
            return Ok(None);
        };
        if matches!(op.source, Source::Target(s) if s == op.target) {
            return Err(RenderError::InvalidComposition(
                "a draw reads the target it writes".into(),
            ));
        }
        let cover = match op.cover {
            Cover::Chunk(key) => Some(chunks.get(&key).ok_or_else(|| missing_chunk(key))?),
            Cover::Whole | Cover::Pixels(_) => None,
        };
        let Some(texture) = resolve(&op.source, targets, chunks, missed)? else {
            return Ok(None);
        };
        if let Some((reads, bounds)) = rows_of(op, &texture) {
            return Ok(Some(Painting {
                op,
                spans: spans(clip_span(bounds, size), op),
                reads,
            }));
        }
        let Some(map) = texel_map(op, &texture) else {
            return Ok(None);
        };
        let (x0, y0, x1, y1) = shape.pixel_bounds(size.0, size.1);
        Ok(Some(Painting {
            op,
            spans: spans((x0, x1, y0, y1), op),
            reads: Reads::Sampled {
                shape,
                texture,
                map,
                cover,
            },
        }))
    }

    /// The rectangles of the target the draw covers.
    pub(crate) fn spans(&self) -> &[Span] {
        &self.spans
    }

    /// Paints the rows `rows` of the draw into `dst`.
    pub(crate) fn paint(&self, dst: &mut Pixmap, rows: &Range<u32>) {
        for &(x0, x1, y0, y1) in &self.spans {
            let span = (x0, x1, y0.max(rows.start), y1.min(rows.end));
            match &self.reads {
                Reads::Rows { src, by } => paint_rows(dst, src, *by, span),
                Reads::Sampled {
                    shape,
                    texture,
                    map,
                    cover,
                } => paint_sampled(dst, self.op, (shape, texture, map, *cover), span),
            }
        }
    }
}

/// The map from target px to the texels `texture` is sampled at.
///
/// Every source but an external frame is already in its own px, so `op.map` is used as it is.
/// An external frame's map ends at the item rect space: it is taken to the
/// frame's px here, by the size of the CPU pixels and the source rectangle, as the GPU does.
/// None when the item rect has no area in target px.
fn texel_map(op: &DrawOp<'_>, texture: &Texture<'_>) -> Option<Projective> {
    let (Source::External { source, .. }, Texture::Premultiplied(straight)) = (&op.source, texture)
    else {
        return Some(op.map);
    };
    let (w, h) = (
        f64::from(straight.pixels.width),
        f64::from(straight.pixels.height),
    );
    let (mut x0, mut y0) = (f64::INFINITY, f64::INFINITY);
    let (mut x1, mut y1) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in &op.polygon.points {
        let q = op.map.apply(*p)?;
        x0 = x0.min(q.x);
        y0 = y0.min(q.y);
        x1 = x1.max(q.x);
        y1 = y1.max(q.y);
    }
    let (rw, rh) = (x1 - x0, y1 - y0);
    if rw <= 0.0 || rh <= 0.0 {
        return None;
    }
    let src = source.unwrap_or(Rect::new(0.0, 0.0, w, h));
    let (sx, sy) = (src.width / rw, src.height / rh);
    let to_texel = Projective {
        m: [
            [sx, 0.0, src.x - x0 * sx],
            [0.0, sy, src.y - y0 * sy],
            [0.0, 0.0, 1.0],
        ],
    };
    Some(op.map.then(to_texel))
}

/// The error for a chunk the plan named but the executor does not hold.
pub(crate) fn missing_chunk(key: ChunkKey) -> RenderError {
    RenderError::InvalidComposition(format!("chunk {key:?} is not rastered"))
}

/// The texture of `source`; None when an external frame has no CPU pixels (it is reported missed).
fn resolve<'a>(
    source: &Source<'a>,
    targets: &'a [Pixmap],
    chunks: &'a Chunks,
    missed: &mut Vec<ExternalFrame>,
) -> Result<Option<Texture<'a>>, RenderError> {
    Ok(match source {
        Source::Chunk(key) => Some(Texture::Premul(
            chunks.get(key).ok_or_else(|| missing_chunk(*key))?,
        )),
        Source::Target(t) => Some(Texture::Premul(&targets[*t as usize])),
        Source::External { frame, cpu, source } => match cpu {
            Some(pixels) => Some(Texture::Premultiplied(Premultiplied {
                pixels,
                source: *source,
            })),
            None => {
                missed.push(*frame);
                None
            }
        },
    })
}

/// What a source-over copy of a premultiplied texture moved by whole pixels into a pixel-aligned
/// rectangle reads, and the rectangle. `None` when the op is not of that kind.
fn rows_of<'a>(
    op: &DrawOp<'_>,
    texture: &Texture<'a>,
) -> Option<(Reads<'a>, (i64, i64, i64, i64))> {
    let Texture::Premul(src) = texture else {
        return None;
    };
    if matches!(op.cover, Cover::Chunk(_))
        || op.opacity != 1.0
        || op.blend != BlendMode::Normal
        || op.composite != Composite::SourceOver
    {
        return None;
    }
    let by = integer_translation(&op.map)?;
    Some((Reads::Rows { src, by }, pixel_rect(&op.polygon.points)?))
}

/// Blends the pixels of `src`, which lie `by` from those of `dst`, into the part of `span` they cover.
fn paint_rows(dst: &mut Pixmap, src: &Pixmap, (tx, ty): (i64, i64), (x0, x1, y0, y1): Span) {
    let (w, sw, sh) = (dst.size().0, src.size().0, src.size().1);
    // The columns whose source pixel lies inside the chunk.
    let (x0, x1) = (
        i64::from(x0).max(-tx),
        i64::from(x1).min(i64::from(sw) - tx),
    );
    if x0 >= x1 {
        return;
    }
    for y in y0..y1 {
        let sy = i64::from(y) + ty;
        if sy < 0 || sy >= i64::from(sh) {
            continue;
        }
        let stride = w as usize * 4;
        let d0 = y as usize * stride + x0 as usize * 4;
        let d1 = y as usize * stride + x1 as usize * 4;
        let s0 = sy as usize * sw as usize * 4 + (x0 + tx) as usize * 4;
        blend_row(&mut dst.data[d0..d1], &src.data[s0..s0 + d1 - d0]);
    }
}

/// The bytes of the blocks `blend_row` works in: 16 pixels, which the compiler turns into SIMD.
const BLEND_BLOCK: usize = 64;

/// Source-over of the premultiplied RGBA8 pixels `src` onto `dst` (equal lengths, whole pixels).
/// Most of a layer is transparent or opaque: a block of only such pixels is left or copied.
fn blend_row(dst: &mut [u8], src: &[u8]) {
    let (dst_blocks, dst_rest) = dst.as_chunks_mut::<BLEND_BLOCK>();
    let (src_blocks, src_rest) = src.as_chunks::<BLEND_BLOCK>();
    for (d, s) in dst_blocks.iter_mut().zip(src_blocks) {
        let (pixels, _) = s.as_chunks::<4>();
        let (any, every) = pixels.iter().fold((0, u32::MAX), |(any, every), px| {
            let px = u32::from_le_bytes(*px);
            (any | px, every & px)
        });
        if every >> 24 == 255 {
            *d = *s;
        } else if any != 0 {
            blend_block(d, s);
        }
    }
    let (mut d, mut s) = ([0; BLEND_BLOCK], [0; BLEND_BLOCK]);
    d[..dst_rest.len()].copy_from_slice(dst_rest);
    s[..src_rest.len()].copy_from_slice(src_rest);
    blend_block(&mut d, &s);
    dst_rest.copy_from_slice(&d[..dst_rest.len()]);
}

/// Integer source-over of whole pixels: `s + d · (255 − a) / 255`, rounded to nearest.
fn blend_block(dst: &mut [u8; BLEND_BLOCK], src: &[u8; BLEND_BLOCK]) {
    // What each channel lets through, in its own byte: every channel is then worked out alike.
    let mut left = [0; BLEND_BLOCK];
    for (left, px) in left
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(src.as_chunks::<4>().0)
    {
        let one = !u32::from_le_bytes(*px) >> 24;
        let two = one | (one << 8);
        *left = (two | (two << 16)).to_le_bytes();
    }
    for ((d, s), left) in dst.iter_mut().zip(src).zip(left) {
        let scaled = u16::from(*d) * u16::from(left) + 127;
        // Exactly `scaled / 255` for every value a `u8 · u8 + 127` takes.
        *d = s.saturating_add(((scaled + 1 + (scaled >> 8)) >> 8) as u8);
    }
}

/// Blends every covered pixel of `span` with the texture sampled through the map.
fn paint_sampled(
    dst: &mut Pixmap,
    op: &DrawOp<'_>,
    (shape, texture, map, cover): (&Shape<'_>, &Texture<'_>, &Projective, Option<&Pixmap>),
    (x0, x1, y0, y1): Span,
) {
    for y in y0..y1 {
        for x in x0..x1 {
            let p = Point::new(f64::from(x) + 0.5, f64::from(y) + 0.5);
            let coverage = shape.coverage(p);
            if coverage <= 0.0 {
                continue;
            }
            let Some(q) = map.apply(p) else {
                continue;
            };
            let cover_alpha =
                cover.map_or(1.0, |c| f64::from(c.texel(i64::from(x), i64::from(y))[3]));
            let k = op.opacity * coverage * cover_alpha;
            if k <= 0.0 {
                continue;
            }
            let s = texture.sample(q, op.sampling == Sampling::Nearest);
            let s: Premul = s.map(|v| v * k as f32);
            let d = dst.get(x, y);
            dst.set(x, y, combine(s, d, op.blend, op.composite));
        }
    }
}

/// A rectangle of target px `[x0, x1) × [y0, y1)`.
pub(crate) type Span = (u32, u32, u32, u32);

/// The rectangles `op` loops over: `bounds` inside the pixels its clips leave, and inside each of
/// its scissor rectangles. A rectangle may be empty.
pub(crate) fn spans(bounds: Span, op: &DrawOp<'_>) -> Vec<Span> {
    let bounds = match op.cover {
        Cover::Pixels(r) => inside(bounds, &r),
        Cover::Whole | Cover::Chunk(_) => bounds,
    };
    match &op.scissor {
        Scissor::Off => vec![bounds],
        Scissor::Rects(rects) => {
            debug_assert!(disjoint(rects), "the scissor rectangles overlap");
            rects.iter().map(|r| inside(bounds, r)).collect()
        }
    }
}

/// The part of `span` inside `r`; its ends meet when nothing of it is.
fn inside((x0, x1, y0, y1): Span, r: &PixelRect) -> Span {
    let (x0, y0) = (x0.max(r.x), y0.max(r.y));
    (
        x0,
        x1.min(r.x + r.width).max(x0),
        y0,
        y1.min(r.y + r.height).max(y0),
    )
}

/// Whether no two of `rects` overlap.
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

/// The pixel rectangle `(x0, x1, y0, y1)` clipped to a target of `size`.
pub(crate) fn clip_span((x0, x1, y0, y1): (i64, i64, i64, i64), size: (u32, u32)) -> Span {
    let (w, h) = (i64::from(size.0), i64::from(size.1));
    (
        x0.clamp(0, w) as u32,
        x1.clamp(0, w) as u32,
        y0.clamp(0, h) as u32,
        y1.clamp(0, h) as u32,
    )
}

#[cfg(test)]
mod tests {
    //! Role: Tests of the integer blend against its formula.
    use super::{BLEND_BLOCK, blend_row};

    #[test]
    fn blending_rounds_every_channel_to_nearest_and_stops_at_255() {
        let expected = |under: u8, over: u8, alpha: u8| {
            let left = (f64::from(under) * f64::from(255 - alpha) / 255.0).round();
            (left as u32 + u32::from(over)).min(255) as u8
        };
        for alpha in 0..=255_u8 {
            for under in 0..=255_u8 {
                // A color over its alpha is not a premultiplied one: its sum stops at 255.
                for over in [0, alpha / 2, alpha, 255] {
                    let (dst, src) = ([under, 255 - under, 7, under], [over, 0, over, alpha]);
                    let blended =
                        std::array::from_fn::<u8, 4, _>(|i| expected(dst[i], src[i], alpha));
                    // A block and a rest that is shorter than one.
                    let mut row = dst.repeat(BLEND_BLOCK / 4 + 1);
                    blend_row(&mut row, &src.repeat(BLEND_BLOCK / 4 + 1));
                    assert!(
                        row.as_chunks::<4>().0.iter().all(|px| *px == blended),
                        "{src:?} over {dst:?}: {:?}, not {blended:?}",
                        &row[..4]
                    );
                }
            }
        }
    }
}
