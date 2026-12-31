//! Role: The axis labels of the charts.

use crate::color::MUTED_FOREGROUND;
use kivact::draw::{Draw, TextBaseline, TextFormat};
use kivact::geometry::Point;
use kivact::style::TextAlign;

/// The font size of the axis labels.
pub(super) const LABEL_SIZE: f64 = 12.0;
/// The height of a capital letter against the font size.
const CAPITAL: f64 = 0.71;

/// Where a label lies against its point, by the height of its capitals.
#[derive(Clone, Copy)]
pub(super) enum Anchor {
    /// The label stands on the point.
    Above,
    /// The point is halfway up the label.
    Middle,
    /// The label hangs from the point.
    Below,
}

pub(super) fn label(d: &mut Draw, text: &str, at: Point, align: TextAlign, anchor: Anchor) {
    let drop = match anchor {
        Anchor::Above => 0.0,
        Anchor::Middle => CAPITAL / 2.0,
        Anchor::Below => CAPITAL,
    };
    let format = TextFormat {
        size: LABEL_SIZE,
        color: MUTED_FOREGROUND,
        align,
        baseline: TextBaseline::Alphabetic,
        ..TextFormat::default()
    };
    d.text(text, Point::new(at.x, at.y + drop * LABEL_SIZE), format);
}
