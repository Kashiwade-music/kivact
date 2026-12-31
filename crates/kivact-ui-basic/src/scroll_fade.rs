//! Role: The fade over the edges of a scroller that have more content.
//!
//! `scroll-fade-x` and `scroll-fade-b`: a mask of the scroller's own box, up to
//! 40 px (12% of the box) at an edge, growing over the last 96 px of hidden content.

use kivact::geometry::{Edges, Size};
use kivact::motion::Easing;
use kivact::state::memo;
use kivact::style::{Color, Style, linear_gradient, pct, style};
use kivact::view::{NodeRef, scroll_overflow};

/// The hidden length over which a fade grows to its full size.
const REVEAL: f64 = 96.0;
/// The largest fade, in px and as a share of the scroller.
const FADE: (f64, f64) = (40.0, 0.12);

/// A style that fades the left and the right edge of `scroller` while content
/// is hidden past them. Setup only (it creates a memo).
#[track_caller]
pub(crate) fn fade_x(scroller: NodeRef) -> impl Fn() -> Style + 'static {
    let (overflow, rect) = (scroll_overflow(scroller), scroller.rect());
    let fades = memo(move || {
        let width = rect.get().map_or(0.0, |rect| rect.width);
        let hidden = overflow.get();
        (length(hidden.left, width), length(hidden.right, width))
    });
    move || {
        let (start, end) = fades.get();
        mask(90.0, start, end)
    }
}

/// A style that fades the edges of a scroller of size `viewport` with `hidden`
/// content past them: the top and bottom, or the left and right when
/// `sideways`.
pub(crate) fn fade_edges(hidden: Edges<f64>, viewport: Size, sideways: bool) -> Style {
    let (angle, start, end, side) = if sideways {
        (90.0, hidden.left, hidden.right, viewport.width)
    } else {
        (180.0, hidden.top, hidden.bottom, viewport.height)
    };
    mask(angle, length(start, side), length(end, side))
}

/// A style that fades the bottom edge of a scroller `height` px high with
/// `hidden` px below it.
pub(crate) fn fade_bottom(hidden: f64, height: f64) -> Style {
    mask(180.0, 0.0, length(hidden, height))
}

/// A mask along `angle` with a fade of `start` and `end` px at its two ends.
fn mask(angle: f64, start: f64, end: f64) -> Style {
    if start == 0.0 && end == 0.0 {
        return style();
    }
    let edge = |fade: f64| {
        if fade > 0.0 {
            Color::TRANSPARENT
        } else {
            Color::BLACK
        }
    };
    style().mask(
        linear_gradient(angle)
            .stop(edge(start), 0.0)
            .stop(Color::BLACK, start)
            .stop(Color::BLACK, pct(100.0) - end)
            .stop(edge(end), pct(100.0)),
    )
}

/// The fade at an edge with `hidden` px past it, in a scroller `side` px long.
fn length(hidden: f64, side: f64) -> f64 {
    let full = FADE.0.min(side * FADE.1);
    full * Easing::EaseInOut.apply((hidden / REVEAL).clamp(0.0, 1.0))
}
