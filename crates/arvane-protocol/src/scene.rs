//! Role: Portable display lists, CPU frames and external GPU frames.
//! Frame bytes are premultiplied RGBA8.

use std::sync::Arc;

use crate::effect::BoxShadow;
use crate::paint::RasterPaint;
use kivact_types::PaintOrder;
use kivact_types::color::Rgba;
use kivact_types::geometry::Affine;
use kivact_types::geometry::{Point, Rect};
use kivact_types::pixel::BlendMode;
use kivact_types::pixel::Pixels;
use kivact_types::scene::Stroke;
use kivact_types::scene::{Outline, PathCmd};
use kivact_types::shaped::GlyphRunSnapshot;

/// Portable drawing operation, usable on any thread.
///
/// Coordinates are logical pixels, mapped by the open transforms. Groups
/// nest: [`RenderCmd::PushClip`], [`RenderCmd::PushTransform`] and
/// [`RenderCmd::PushGroup`] each open a group that the next pop of the
/// same kind closes, and every pop must close the innermost open group (at
/// most 256 open at once); groups that cross are an invalid scene.
/// `arvane-render`'s `draw.rs` gives every command its meaning, the same on
/// the CPU and the GPU.
///
/// A pushed transform applies inside the enclosing ones and maps
/// everything up to its pop: rectangles, paths, glyphs, images, clips,
/// shadows, groups and the paints' own coordinates. Under a transform that
/// flattens everything to a line or a point (determinant 0), and inside a
/// group of opacity 0, nothing is drawn up to the matching pop. Every
/// value is Arvane's own type: no rasterizer vocabulary (vello, peniko,
/// kurbo) appears here.
#[derive(Clone, Debug, PartialEq)]
pub enum RenderCmd {
    /// An image with a source rectangle in natural pixels and optional nearest-neighbor sampling.
    ImageSampled {
        /// Pixels.
        image: Pixels,
        /// Destination.
        rect: Rect,
        /// Source pixels; None draws the whole image.
        source: Option<Rect>,
        /// Group opacity.
        opacity: f64,
        /// Disable smoothing.
        pixelated: bool,
    },
    /// Filled rectangular bounds.
    Rect {
        /// Bounds.
        rect: Rect,
        /// RasterPaint.
        fill: RasterPaint,
    },
    /// Filled bounds with uniform corner radius.
    RoundedRect {
        /// Bounds.
        rect: Rect,
        /// Radius.
        radius: f64,
        /// RasterPaint.
        fill: RasterPaint,
    },
    /// Filled bounds with independent corner radii.
    RoundedRectCorners {
        /// Bounds.
        rect: Rect,
        /// Top-left, top-right, bottom-right, bottom-left radii.
        radii: [f64; 4],
        /// RasterPaint.
        fill: RasterPaint,
    },
    /// Stroked bounds with uniform corner radius.
    StrokeRect {
        /// Bounds.
        rect: Rect,
        /// Stroke width.
        width: f64,
        /// Color.
        color: Rgba,
        /// Radius.
        radius: f64,
    },
    /// Stroked bounds with independent corner radii.
    StrokeRoundedRectCorners {
        /// Bounds.
        rect: Rect,
        /// Stroke width.
        width: f64,
        /// Color.
        color: Rgba,
        /// Top-left, top-right, bottom-right, bottom-left radii.
        radii: [f64; 4],
    },
    /// Stroked line. Renderers move a horizontal or vertical line whose
    /// width is a whole number of device pixels onto the pixel grid.
    Line {
        /// Start.
        from: Point,
        /// End.
        to: Point,
        /// Stroke width.
        width: f64,
        /// Color.
        color: Rgba,
    },
    /// Filled or stroked path.
    Path {
        /// Path geometry.
        cmds: Vec<PathCmd>,
        /// Optional fill color.
        fill: Option<Rgba>,
        /// Optional stroke width and color.
        stroke: Option<(f64, Rgba)>,
    },
    /// A box shadow: `rect` with rounded corners, blurred by a gaussian of
    /// standard deviation `std_dev` (more than zero). Renderers draw it
    /// within `rect` grown by [`SHADOW_REACH`] × `std_dev` on each side.
    /// Each corner's radius shapes the quarter of the shadow around it
    /// (split at the center of `rect`).
    Shadow {
        /// The shadow's shape before blurring.
        rect: Rect,
        /// Top-left, top-right, bottom-right, bottom-left radii.
        radii: [f64; 4],
        /// Standard deviation of the gaussian blur.
        std_dev: f64,
        /// Color.
        color: Rgba,
    },
    /// A run of already shaped glyphs.
    Glyphs {
        /// Immutable layout-local glyph payload.
        run: GlyphRunSnapshot,
        /// Logical translation before the active scene transform.
        origin: Point,
        /// Fill paint; `None` fills with the shaped run's color.
        fill: Option<RasterPaint>,
        /// Outline stroke drawn with the fill (CSS `-webkit-text-stroke`).
        stroke: Option<GlyphStroke>,
        /// Which of fill and stroke is drawn first.
        order: PaintOrder,
    },
    /// An image stretched to bounds.
    Image {
        /// Pixels.
        image: Pixels,
        /// Destination.
        rect: Rect,
        /// Alpha multiplier in `[0, 1]`, applied by the renderer.
        opacity: f64,
    },
    /// Intersect current clip with these bounds.
    PushClip(Rect),
    /// Restore the preceding clip; lists must be balanced.
    PopClip,
    /// A shape filled with a paint.
    FillShape {
        /// Outline.
        shape: Outline,
        /// RasterPaint.
        paint: RasterPaint,
    },
    /// A shape's outline stroked with a paint. A zero-length contour (or
    /// dash) with round or square caps draws a dot.
    StrokeShape {
        /// Outline (polygons and rounded rects are closed; a path's open
        /// contours stay open).
        shape: Outline,
        /// Line style.
        stroke: Stroke,
        /// RasterPaint.
        paint: RasterPaint,
    },
    /// A CSS box shadow, outer or inset, of a box with elliptical corners.
    BoxShadow(BoxShadow),
    /// Map the coordinates of every command up to the matching
    /// [`RenderCmd::PopTransform`] by this transform, then by the
    /// enclosing ones. Glyphs under a rotation, skew or non-uniform scale
    /// are drawn from unhinted outlines.
    PushTransform(Affine),
    /// Close the innermost transform.
    PopTransform,
    /// Draw the commands up to the matching [`RenderCmd::PopGroup`] as one
    /// group: clipped, faded and blended as the [`Group`] says. Effects that
    /// need the group's pixels are compositor layers instead.
    PushGroup(Group),
    /// Close the innermost group.
    PopGroup,
}

/// A group of commands composited as one inside a chunk: clipped, faded and
/// blended, as a Vello layer. Effects that need the group's pixels (filters,
/// masks, backdrops, Porter–Duff operators, 3D) are compositor layers instead.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    /// Outline the group is clipped to.
    pub clip: Option<Outline>,
    /// Group opacity.
    pub opacity: f64,
    /// Blend with what is beneath.
    pub blend: BlendMode,
    /// Gaussian blur of the group (std_dev in group space). Only text and
    /// box shadows use it; the `filter` property never lowers to it.
    pub blur: Option<f64>,
}

/// The outline stroke of a glyph run.
#[derive(Clone, Debug, PartialEq)]
pub struct GlyphStroke {
    /// Line style of the outline.
    pub stroke: Stroke,
    /// RasterPaint of the outline.
    pub paint: RasterPaint,
}

impl RenderCmd {
    /// Whether this is the command `other`, with the same glyph run (see [`RenderScene::same`]).
    fn same(&self, other: &RenderCmd) -> bool {
        let shared = match (self, other) {
            (RenderCmd::Glyphs { run: a, .. }, RenderCmd::Glyphs { run: b, .. }) => {
                a.same_allocation(b)
            }
            _ => true,
        };
        shared && self == other
    }
}

/// How many standard deviations beyond its rect a [`RenderCmd::Shadow`]
/// can be drawn (renderers cut the gaussian off within it, where it is
/// below 0.1%).
pub const SHADOW_REACH: f64 = 3.6;

/// Owned drawing snapshot, usable on any thread. Commands are in logical
/// window pixels before their nested transforms and the frame's raster
/// scale. Source image rectangles explicitly use image pixels instead.
///
/// The commands are held in runs that frames share: a frame that draws kept content again takes
/// its run and copies no command.
#[derive(Clone, Debug, Default)]
pub struct RenderScene {
    /// Drawing operations in paint order, in runs.
    runs: Vec<CommandRun>,
}

/// Consecutive commands of a scene, shared by every scene that draws them.
pub type CommandRun = Arc<Vec<RenderCmd>>;

impl RenderScene {
    /// The commands in paint order.
    pub fn iter(&self) -> impl Iterator<Item = &RenderCmd> {
        self.runs.iter().flat_map(|run| run.iter())
    }

    /// How many commands the scene has.
    pub fn len(&self) -> usize {
        self.runs.iter().map(|run| run.len()).sum()
    }

    /// Whether the scene has no command.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The runs the commands are held in, in paint order.
    pub fn runs(&self) -> &[CommandRun] {
        &self.runs
    }

    /// Whether every run is the one of `other` or holds the same commands, with the same glyph
    /// runs: a renderer knows those by their allocation. Two scenes cut into other runs are not
    /// the same. Kept content costs one comparison a run, however many commands it has.
    pub fn same(&self, other: &RenderScene) -> bool {
        self.runs.len() == other.runs.len()
            && self.runs.iter().zip(&other.runs).all(|(a, b)| {
                Arc::ptr_eq(a, b)
                    || a.len() == b.len() && a.iter().zip(b.iter()).all(|(a, b)| a.same(b))
            })
    }

    /// Append a run of commands, shared with whoever holds it.
    pub fn push_run(&mut self, run: CommandRun) {
        self.runs.push(run);
    }

    /// Append the commands of `scene`, shared with it.
    pub fn append(&mut self, scene: &RenderScene) {
        self.runs.extend(scene.runs.iter().cloned());
    }
}

/// Two scenes are equal when they hold the same commands, however these are cut into runs.
impl PartialEq for RenderScene {
    fn eq(&self, other: &Self) -> bool {
        self.iter().eq(other.iter())
    }
}

impl FromIterator<CommandRun> for RenderScene {
    fn from_iter<I: IntoIterator<Item = CommandRun>>(runs: I) -> Self {
        RenderScene {
            runs: runs.into_iter().collect(),
        }
    }
}

impl From<Vec<RenderCmd>> for RenderScene {
    fn from(commands: Vec<RenderCmd>) -> Self {
        RenderScene {
            runs: vec![Arc::new(commands)],
        }
    }
}

/// Owned CPU raster output; usable on any thread. Its dimensions are
/// physical raster pixels, which may be fewer than the window's physical
/// pixels when the frame budget reduces its raster scale.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CpuFrame {
    /// Physical width.
    pub width: u32,
    /// Physical height.
    pub height: u32,
    /// Exactly width * height * 4 premultiplied RGBA8 bytes, row-major
    /// from the top left, with no row padding.
    pub rgba: Vec<u8>,
}

impl CpuFrame {
    /// Composite over white and encode softbuffer's 0x00RRGGBB pixels.
    pub fn to_softbuffer(&self) -> Vec<u32> {
        self.rgba
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| {
                let white = 255 - u32::from(p[3]);
                ((u32::from(p[0]) + white).min(255) << 16)
                    | ((u32::from(p[1]) + white).min(255) << 8)
                    | (u32::from(p[2]) + white).min(255)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    //! Role: Tests of when two scenes are the same to a renderer.
    use super::*;
    use kivact_types::shaped::{FontSource, GlyphRun};

    const BLACK: Rgba = Rgba {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };

    fn rect(x: f64) -> RenderScene {
        RenderScene::from(vec![RenderCmd::Rect {
            rect: Rect::new(x, 0.0, 4.0, 4.0),
            fill: RasterPaint::Solid(BLACK),
        }])
    }

    fn text(run: &GlyphRunSnapshot) -> RenderScene {
        RenderScene::from(vec![RenderCmd::Glyphs {
            run: run.clone(),
            origin: Point::new(3.0, 4.0),
            fill: None,
            stroke: None,
            order: PaintOrder::FillStroke,
        }])
    }

    #[test]
    fn a_scene_is_the_same_as_one_with_the_same_commands_and_glyph_runs() {
        assert!(rect(1.0).same(&rect(1.0)));
        assert!(!rect(1.0).same(&rect(2.0)));
        assert!(!rect(1.0).same(&RenderScene::default()));
        let run = || {
            GlyphRunSnapshot::new(GlyphRun {
                font: FontSource::from_static(&[]),
                font_index: 0,
                font_size: 24.0,
                glyphs: Vec::new(),
                color: BLACK,
                stroke: None,
                normalized_coords: Vec::new(),
            })
        };
        let kept = run();
        assert!(text(&kept).same(&text(&kept)));
        assert!(!text(&kept).same(&text(&run())), "shaped again");
    }
}
