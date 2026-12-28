//! Role: Edit a scalar by pointer travel from the press, and by whole wheel notches.

use super::handle::ScalarApi;
use crate::InteractionPolicy;
use crate::ScrubPolicy;
use crate::options_cell::OptionsCell;
use crate::policy::scalar::ScalarStep;
use crate::{DragApi, DragCoordinates, DragPhase, DragState, DragUpdate, use_drag};
use kivact_core::custom::Part;
use kivact_core::geometry::Point;
use kivact_core::state::{Callback, IntoValue, Value, Var, callback, var};
use kivact_core::view::{Handled, HandlerResult, Modifiers, Orientation, WheelEvent};
use kivact_macros::Prop;

/// A press that moves no farther than this, in logical pixels, is a click.
const DEAD_ZONE: f64 = 2.0;

/// How a relative drag turns pointer travel into a value.
///
/// ```
/// use kivact::interaction::{RelativeDrag, ScalarStep};
/// use kivact::view::Orientation;
/// // 200 pixels upward cross the whole range.
/// let dial = RelativeDrag::across(Orientation::Vertical, 200.0);
/// assert_eq!(dial.per_pixel, ScalarStep::Position(1.0 / 200.0));
/// // Each pixel to the right adds one unit.
/// let field = RelativeDrag { axis: Orientation::Horizontal, per_pixel: 1.0.into() };
/// assert_eq!(field.per_pixel.amount(), 1.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Prop)]
pub struct RelativeDrag {
    /// The direction that raises the value: up for `Vertical`, else right.
    pub axis: Orientation,
    /// What one logical pixel adds: value units, or a fraction of the travel
    /// of the scalar's [`mapping`](ScalarApi::mapping).
    pub per_pixel: ScalarStep,
}

impl RelativeDrag {
    /// A drag along `axis` that crosses the whole range in `distance` logical
    /// pixels (at least one).
    pub fn across(axis: Orientation, distance: impl Into<f64>) -> Self {
        Self {
            axis,
            per_pixel: ScalarStep::Position(1.0 / distance.into().max(1.0)),
        }
    }

    /// The travel of `delta` along the axis, in the raising direction.
    fn along(self, delta: Point) -> f64 {
        if self.axis == Orientation::Vertical {
            -delta.y
        } else {
            delta.x
        }
    }
}

/// Where a relative drag measures from: the travel at the anchor, the value or
/// position there, and what a pixel adds from there on.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Anchor {
    along: f64,
    origin: f64,
    per_pixel: ScalarStep,
}

impl Anchor {
    /// The value or position the pointer has reached at `along`.
    fn target(self, along: f64) -> ScalarStep {
        let reached = |amount: f64| self.origin + (along - self.along) * amount;
        match self.per_pixel {
            ScalarStep::Value(amount) => ScalarStep::Value(reached(amount)),
            ScalarStep::Position(amount) => ScalarStep::Position(reached(amount)),
        }
    }
}

/// The press of a relative drag.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Press {
    None,
    /// Held inside the dead zone: nothing is written yet.
    Held(Anchor),
    /// Moved past the dead zone: every move writes.
    Moving(Anchor),
}

impl Press {
    fn anchor(self) -> Option<Anchor> {
        match self {
            Press::None => None,
            Press::Held(anchor) | Press::Moving(anchor) => Some(anchor),
        }
    }

    /// The same press measured from `anchor`.
    fn anchored(self, anchor: Anchor) -> Self {
        match self {
            Press::None => Press::None,
            Press::Held(_) => Press::Held(anchor),
            Press::Moving(_) => Press::Moving(anchor),
        }
    }
}

/// Copy handle of a scalar's relative drag, from
/// [`ScalarApi::relative_drag`].
#[derive(Clone, Copy)]
pub struct RelativeDragApi {
    scalar: ScalarApi,
    drag: DragApi<()>,
    options: Value<RelativeDrag>,
    press: Var<Press>,
    click: OptionsCell<Option<Callback<()>>>,
}

impl ScalarApi {
    /// Edit the value by dragging relative to the press, as a dial or a number
    /// field does: the value moves by the pointer's travel from where it was.
    ///
    /// A drag is one edit ([`on_edit`](Self::on_edit)): `Begin` at the press,
    /// `Commit` at the release; Escape and an engine Cancel write the value
    /// from before the press back and report `Cancel`. The fine and coarse keys
    /// of the theme's [`ScrubPolicy`] scale the movement that follows them, so
    /// the value never jumps when a key goes down or up during the drag. A
    /// press that does not move is a click
    /// ([`RelativeDragApi::on_click`]) and writes nothing. Setup only.
    ///
    /// ```no_run
    /// use kivact::interaction::{RelativeDrag, use_scalar};
    /// use kivact::prelude::*;
    /// use kivact::view::Orientation;
    /// let gain = signal(0.5);
    /// let scalar = use_scalar(gain, 0.0..=1.0);
    /// let drag = scalar.relative_drag(RelativeDrag::across(Orientation::Vertical, 200.0));
    /// let dial = node()
    ///     .part(drag.source())
    ///     .on_wheel_default(move |event| scalar.wheel(&event))
    ///     .name("Gain");
    /// # let _ = dial;
    /// ```
    #[track_caller]
    pub fn relative_drag(self, drag: impl IntoValue<RelativeDrag>) -> RelativeDragApi {
        let api = RelativeDragApi {
            scalar: self,
            drag: self.scrub(use_drag::<()>(DragCoordinates::Local)),
            options: drag.into_value(),
            press: var(Press::None),
            click: OptionsCell::new(None),
        };
        api.drag
            .on_start(move |update: DragUpdate<()>| api.start(&update))
            .on_update(move |update: DragUpdate<()>| api.moved(&update))
            .on_modifiers_changed(move |update: DragUpdate<()>| api.reanchor(&update))
            .on_end(move |update: DragUpdate<()>| api.end(&update));
        api
    }

    /// Edit the value by a wheel event: every whole notch
    /// ([`ScrubPolicy::wheel_notch`]) moves one key step, scaled by the fine
    /// key; scrolling up raises. Shorter scrolls, such as a touchpad's, add up,
    /// and a reversed scroll starts anew. All notches of one event are one
    /// edit. The coarse key is ignored: Shift turns a wheel sideways on some
    /// platforms. For a component's own
    /// [`on_wheel_default`](kivact_core::view::Element::on_wheel_default).
    pub fn wheel(self, event: &WheelEvent) -> Handled {
        let delta = event.delta();
        let delta = if delta.y != 0.0 { delta.y } else { delta.x };
        if delta == 0.0 {
            return Handled::No;
        }
        let policy = self.scrub_policy();
        let rest = self.edit.shared.wheel_rest;
        let (notches, left) = notches(rest.get(), -delta, policy.wheel_notch);
        rest.set(left);
        if notches != 0.0 {
            self.once(|| self.step_by(notches * policy.fine_only(event.modifiers())));
        }
        Handled::Yes
    }

    /// The theme's scrub policy now.
    fn scrub_policy(self) -> ScrubPolicy {
        let theme = self.edit.shared.theme.get_untracked();
        theme.ext::<InteractionPolicy>().scrub.clone()
    }
}

/// The whole notches in `rest` and `scrolled` together, and the travel left
/// over. A `notch` that is not positive counts each event as one.
fn notches(rest: f64, scrolled: f64, notch: f64) -> (f64, f64) {
    if !(notch.is_finite() && notch > 0.0) {
        return (scrolled.signum(), 0.0);
    }
    let rest = if rest * scrolled < 0.0 { 0.0 } else { rest };
    let total = rest + scrolled;
    let whole = (total / notch).trunc();
    (whole, total - whole * notch)
}

impl RelativeDragApi {
    /// Call `f` when a press is released without having moved the value, as a
    /// number field opens its text on a click. Setup only.
    pub fn on_click<R: HandlerResult>(self, f: impl Fn() -> R + 'static) -> Self {
        let f = callback(move |()| f());
        self.click.update(|click| *click = Some(f));
        self
    }

    /// Create the pointer attachment of the element that is dragged.
    #[track_caller]
    pub fn source(self) -> Part<DragState> {
        self.drag.source(())
    }

    /// Whether a press is held (untracked).
    pub fn is_active(self) -> bool {
        self.drag.is_active()
    }

    /// End the drag and write the value from before the press back.
    pub fn cancel(self) {
        self.drag.cancel();
        self.press.set(Press::None);
    }

    /// What a pixel adds now: the options scaled by the held keys.
    fn per_pixel(self, modifiers: Modifiers) -> ScalarStep {
        let factor = self.scalar.scrub_policy().factor(modifiers);
        match self.options.get_untracked().per_pixel {
            ScalarStep::Value(amount) => ScalarStep::Value(amount * factor),
            ScalarStep::Position(amount) => ScalarStep::Position(amount * factor),
        }
    }

    /// An anchor at `along` from the value as it is now, which keeps
    /// saturation and quantization in force.
    fn anchor(self, along: f64, per_pixel: ScalarStep) -> Anchor {
        let value = self.scalar.value().get_untracked();
        let origin = match per_pixel {
            ScalarStep::Value(_) => value,
            ScalarStep::Position(_) => {
                let range = self.scalar.range().get_untracked();
                self.scalar.ops.mapping.get().position(value, range)
            }
        };
        Anchor {
            along,
            origin,
            per_pixel,
        }
    }

    fn start(self, update: &DragUpdate<()>) {
        let anchor = self.anchor(0.0, self.per_pixel(update.modifiers));
        self.press.set(Press::Held(anchor));
    }

    /// Take a new anchor at the pointer when what a pixel adds has changed:
    /// the movement so far keeps what applied to it.
    fn reanchor(self, update: &DragUpdate<()>) {
        let press = self.press.get();
        let per_pixel = self.per_pixel(update.modifiers);
        if press
            .anchor()
            .is_some_and(|anchor| anchor.per_pixel != per_pixel)
        {
            let along = self.options.get_untracked().along(update.delta);
            self.press
                .set(press.anchored(self.anchor(along, per_pixel)));
        }
    }

    fn moved(self, update: &DragUpdate<()>) {
        let along = self.options.get_untracked().along(update.delta);
        // The dead zone applies before the first move only, so dragging back
        // near the start keeps writing.
        if matches!(self.press.get(), Press::Held(_)) && along.abs() <= DEAD_ZONE {
            return;
        }
        self.reanchor(update);
        let Some(anchor) = self.press.get().anchor() else {
            return;
        };
        match anchor.target(along) {
            ScalarStep::Value(value) => self.scalar.set(value),
            ScalarStep::Position(position) => self.scalar.set_position(position),
        };
        self.press.set(Press::Moving(anchor));
    }

    fn end(self, update: &DragUpdate<()>) {
        let clicked = matches!(self.press.get(), Press::Held(_));
        self.press.set(Press::None);
        if clicked
            && update.phase != DragPhase::Cancel
            && let Some(click) = self.click.get()
        {
            click.call(());
        }
    }
}

#[cfg(test)]
mod tests {
    //! Role: Unit tests of the anchor and of the wheel's notches.

    use super::*;

    #[test]
    fn a_target_is_measured_from_its_anchor() {
        let anchor = Anchor {
            along: 10.0,
            origin: 0.5,
            per_pixel: ScalarStep::Position(0.01),
        };
        assert_eq!(anchor.target(10.0), ScalarStep::Position(0.5));
        assert_eq!(anchor.target(30.0), ScalarStep::Position(0.7));
    }

    #[test]
    fn up_and_right_raise() {
        let vertical = RelativeDrag::across(Orientation::Vertical, 100.0);
        let horizontal = RelativeDrag::across(Orientation::Horizontal, 100.0);
        assert_eq!(vertical.along(Point::new(7.0, -3.0)), 3.0);
        assert_eq!(horizontal.along(Point::new(7.0, -3.0)), 7.0);
    }

    #[test]
    fn small_scrolls_add_up_and_a_reversal_starts_anew() {
        assert_eq!(notches(0.0, 25.0, 60.0), (0.0, 25.0));
        assert_eq!(notches(50.0, 25.0, 60.0), (1.0, 15.0));
        assert_eq!(notches(50.0, -20.0, 60.0), (0.0, -20.0));
        assert_eq!(notches(0.0, -3.0, 0.0), (-1.0, 0.0));
    }
}
