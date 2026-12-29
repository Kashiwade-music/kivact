//! Role: Where a scene is drawn, shared by the CPU and the GPU raster.

use kivact_types::Point;

/// Where a scene is drawn: a frame of `size` device px whose top left corner
/// is the logical point `origin`, at `scale` device px per logical px.
#[derive(Clone, Copy, Debug)]
pub struct Canvas {
    /// The logical point at the frame's top left corner.
    pub origin: Point,
    /// Device px per logical px.
    pub scale: f64,
    /// The frame's size in device px.
    pub size: (u16, u16),
}
