//! Role: How far the pointer travels to move a numeric control's value.

use kivact::geometry::Rect;
use kivact::interaction::{RelativeDrag, RelativeDragApi, ScalarApi, ScalarStep};
use kivact::state::Value;
use kivact::view::Orientation;

use super::types::NumericKind;

/// The travel a control without a layout box yet scrubs its range over.
const UNPLACED_EXTENT: f64 = 160.0;
/// The shortest travel a control scrubs its range over.
const MIN_EXTENT: f64 = 60.0;

/// What decides the pointer travel of a control's scrub.
#[derive(Clone, Copy)]
pub(super) struct Travel {
    pub(super) kind: NumericKind,
    pub(super) horizontal: Value<bool>,
    /// The caller's `drag_distance`.
    pub(super) distance: Option<Value<f64>>,
    pub(super) step: Value<ScalarStep>,
    pub(super) rect: Value<Option<Rect>>,
}

impl Travel {
    /// The scrub now: upward for a knob or a vertical fader, rightward
    /// otherwise. A valid `distance` moves the whole range over that many
    /// pixels; a number field otherwise moves one step per pixel; every other
    /// kind moves the range over its own extent.
    fn relative_drag(self) -> RelativeDrag {
        let horizontal = self.horizontal.get();
        let upward = matches!(self.kind, NumericKind::Knob | NumericKind::Fader) && !horizontal;
        let axis = if upward {
            Orientation::Vertical
        } else {
            Orientation::Horizontal
        };
        let distance = self.distance.map(|distance| distance.get());
        if let Some(distance) = distance.filter(|d| d.is_finite() && *d > 0.0) {
            return RelativeDrag::across(axis, distance);
        }
        if self.kind == NumericKind::Number {
            return RelativeDrag {
                axis,
                per_pixel: self.step.get(),
            };
        }
        let extent = self.rect.get().map_or(UNPLACED_EXTENT, |rect| {
            if self.kind == NumericKind::Slider || horizontal {
                rect.width
            } else {
                rect.height
            }
        });
        RelativeDrag::across(axis, extent.max(MIN_EXTENT))
    }
}

/// The scrub of a control: `scalar` edited by the pointer travel `travel` gives.
pub(super) fn relative_drag(scalar: ScalarApi, travel: Travel) -> RelativeDragApi {
    scalar.relative_drag(move || travel.relative_drag())
}
