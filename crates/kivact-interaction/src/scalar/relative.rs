//! Role: Edit a scalar by pointer travel from the press, and by whole wheel notches.

use super::handle::ScalarApi;
use crate::InteractionPolicy;
use crate::ScrubPolicy;
use crate::options_cell::OptionsCell;
use crate::policy::scalar::ScalarStep;
use crate::{DragApi, DragCoordinates, DragPhase, DragState, DragUpdate, use_drag};
use kivact_core::custom::Part;
use kivact_core::geometry::Point;
use kivact_core::state::{Callback, IntoHandler, IntoValue, Value, Var, var};
use kivact_core::view::{Handled, Modifiers, Orientation, WheelEvent};
use kivact_macros::Prop;

/// The dead zone of a new [`RelativeDrag`], in logical pixels.
const DEAD_ZONE: f64 = 2.0;

/// What a relative drag does with travel past an end of the range.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Overshoot {
    /// It counts: the value leaves the end once the pointer has come back over
    /// it, so a value stays at the pointer position it was reached at.
    #[default]
    Keep,
    /// It is dropped: the value leaves the end as soon as the pointer turns
    /// back.
    Drop,
}

/// How a relative drag turns pointer travel into a value.
///
/// ```
/// use kivact::interaction::{Overshoot, RelativeDrag, ScalarStep};
/// use kivact::view::Orientation;
/// // 200 pixels upward cross the whole range.
/// let dial = RelativeDrag::across(Orientation::Vertical, 200.0);
/// assert_eq!(dial.per_pixel, ScalarStep::Position(1.0 / 200.0));
/// // Each pixel to the right adds one unit.
/// let field = RelativeDrag::new(Orientation::Horizontal, 1.0);
/// assert_eq!(field.per_pixel, ScalarStep::Value(1.0));
/// // The first pixel already moves the value, and turning back at an end does too.
/// let direct = RelativeDrag { dead_zone: 0.0, overshoot: Overshoot::Drop, ..dial };
/// assert_eq!(direct.per_pixel, dial.per_pixel);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Prop)]
pub struct RelativeDrag {
    /// The direction that raises the value: up for `Vertical`, else right.
    pub axis: Orientation,
    /// What one logical pixel adds: value units, or a fraction of the travel
    /// of the scalar's [`mapping`](ScalarApi::mapping).
    pub per_pixel: ScalarStep,
    /// How far a press may move, in logical pixels, and still be a click
    /// (default 2). Travel inside it counts once the press leaves it. With 0
    /// every move along the axis writes.
    pub dead_zone: f64,
    /// What travel past an end of the range does (default
    /// [`Overshoot::Keep`]).
    pub overshoot: Overshoot,
}

impl RelativeDrag {
    /// A drag along `axis` that adds `per_pixel` for each logical pixel.
    pub fn new(axis: Orientation, per_pixel: impl Into<ScalarStep>) -> Self {
        Self {
            axis,
            per_pixel: per_pixel.into(),
            dead_zone: DEAD_ZONE,
            overshoot: Overshoot::default(),
        }
    }

    /// A drag along `axis` that crosses the whole range in `distance` logical
    /// pixels (at least one).
    pub fn across(axis: Orientation, distance: impl Into<f64>) -> Self {
        Self::new(axis, ScalarStep::Position(1.0 / distance.into().max(1.0)))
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
    fn target(self, along: f64) -> f64 {
        self.origin + (along - self.along) * self.per_pixel.amount()
    }

    /// The anchor at `along` with the value or position reached there, kept
    /// between `ends`.
    fn moved_to(self, along: f64, (min, max): (f64, f64)) -> Self {
        Self {
            along,
            origin: self.target(along).clamp(min, max),
            ..self
        }
    }

    /// The anchor to go on from after a move to `along`: the same one, unless
    /// the travel past one of the `ends` is dropped.
    fn after(self, along: f64, ends: (f64, f64), overshoot: Overshoot) -> Self {
        let target = self.target(along);
        if overshoot == Overshoot::Drop && (target < ends.0 || target > ends.1) {
            self.moved_to(along, ends)
        } else {
            self
        }
    }
}

/// The press of a relative drag. `last` is the travel at its last event.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Press {
    None,
    /// Held inside the dead zone: nothing is written yet.
    Held {
        anchor: Anchor,
        last: f64,
    },
    /// Moved past the dead zone: every move writes.
    Moving {
        anchor: Anchor,
        last: f64,
    },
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
    /// the value never jumps when a key goes down or up during the drag, and
    /// travel that has not made a whole step of the range yet is kept. A
    /// press that stays inside [`RelativeDrag::dead_zone`] is a click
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
            .on_modifiers_changed(move |update: DragUpdate<()>| {
                api.press.set(api.scaled(update.modifiers));
            })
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
    #[track_caller]
    pub fn wheel(self, event: &WheelEvent) -> Handled {
        self.wheel_notches(event, |notches| {
            self.step_by(notches * self.scrub_policy().fine_only(event.modifiers()))
        })
    }

    /// As [`wheel`](Self::wheel), with every whole notch moving `step` instead
    /// of the key step, for a component whose wheel and keys move by different
    /// amounts. No key scales `step`: read the event's modifiers to choose it.
    ///
    /// ```no_run
    /// use kivact::interaction::{ScalarStep, use_scalar};
    /// use kivact::prelude::*;
    /// use kivact::view::WheelEvent;
    /// let gain = signal(0.5);
    /// let scalar = use_scalar(gain, 0.0..=1.0);
    /// let dial = node().name("Gain").on_wheel_default(move |event: WheelEvent| {
    ///     let step = if event.modifiers().ctrl { 0.004 } else { 0.025 };
    ///     scalar.wheel_by(&event, ScalarStep::Position(step))
    /// });
    /// # let _ = dial;
    /// ```
    #[track_caller]
    pub fn wheel_by(self, event: &WheelEvent, step: impl Into<ScalarStep>) -> Handled {
        let step = step.into();
        self.wheel_notches(event, |notches| self.ops.step_by(notches, step))
    }

    /// Run `write` as one edit with the whole notches `event` completes.
    fn wheel_notches(self, event: &WheelEvent, write: impl FnOnce(f64) -> bool) -> Handled {
        let delta = event.delta();
        let delta = if delta.y != 0.0 { delta.y } else { delta.x };
        if delta == 0.0 {
            return Handled::No;
        }
        let rest = self.edit.shared.wheel_rest;
        let (notches, left) = notches(rest.get(), -delta, self.scrub_policy().wheel_notch);
        rest.set(left);
        if notches != 0.0 {
            self.once(|| write(notches));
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
    pub fn on_click<M>(self, f: impl IntoHandler<(), M>) -> Self {
        let f = Callback::from_handler(f.into_handler());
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

    /// An anchor at `along` from the value as it is now.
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

    /// The lowest and highest target of a drag in the space of `per_pixel`.
    fn ends(self, per_pixel: ScalarStep) -> (f64, f64) {
        match per_pixel {
            ScalarStep::Value(_) => {
                let range = self.scalar.range().get_untracked();
                (range.min(), range.max())
            }
            ScalarStep::Position(_) => (0.0, 1.0),
        }
    }

    fn start(self, update: &DragUpdate<()>) {
        let anchor = self.anchor(0.0, self.per_pixel(update.modifiers));
        self.press.set(Press::Held { anchor, last: 0.0 });
    }

    /// The press with what a pixel adds under `modifiers`. When that has
    /// changed, a new anchor is taken where the pointer last was: the movement
    /// so far keeps what applied to it, travel past an end is dropped and
    /// travel inside one step of the range stays.
    fn scaled(self, modifiers: Modifiers) -> Press {
        let per_pixel = self.per_pixel(modifiers);
        match self.press.get() {
            Press::Held { anchor, last } if anchor.per_pixel != per_pixel => Press::Held {
                anchor: self.anchor(last, per_pixel),
                last,
            },
            Press::Moving { anchor, last } if anchor.per_pixel != per_pixel => {
                let same_space =
                    std::mem::discriminant(&anchor.per_pixel) == std::mem::discriminant(&per_pixel);
                let anchor = if same_space {
                    Anchor {
                        per_pixel,
                        ..anchor.moved_to(last, self.ends(per_pixel))
                    }
                } else {
                    self.anchor(last, per_pixel)
                };
                Press::Moving { anchor, last }
            }
            press => press,
        }
    }

    fn moved(self, update: &DragUpdate<()>) {
        let options = self.options.get_untracked();
        let along = options.along(update.delta);
        let anchor = match self.scaled(update.modifiers) {
            Press::None => return,
            // The dead zone applies before the first move only, so dragging
            // back near the start keeps writing.
            Press::Held { anchor, .. } if along.abs() <= options.dead_zone => {
                self.press.set(Press::Held {
                    anchor,
                    last: along,
                });
                return;
            }
            Press::Held { anchor, .. } | Press::Moving { anchor, .. } => anchor,
        };
        let target = anchor.target(along);
        match anchor.per_pixel {
            ScalarStep::Value(_) => self.scalar.set(target),
            ScalarStep::Position(_) => self.scalar.set_position(target),
        };
        let ends = self.ends(anchor.per_pixel);
        self.press.set(Press::Moving {
            anchor: anchor.after(along, ends, options.overshoot),
            last: along,
        });
    }

    fn end(self, update: &DragUpdate<()>) {
        let clicked = matches!(self.press.get(), Press::Held { .. });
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

    const ENDS: (f64, f64) = (0.0, 1.0);

    fn anchor() -> Anchor {
        Anchor {
            along: 10.0,
            origin: 0.5,
            per_pixel: ScalarStep::Position(0.01),
        }
    }

    #[test]
    fn a_target_is_measured_from_its_anchor() {
        assert_eq!(anchor().target(10.0), 0.5);
        assert_eq!(anchor().target(30.0), 0.7);
    }

    #[test]
    fn travel_past_an_end_counts_only_when_it_is_kept() {
        let kept = anchor().after(100.0, ENDS, Overshoot::Keep);
        assert_eq!(kept, anchor());
        let dropped = anchor().after(100.0, ENDS, Overshoot::Drop);
        assert_eq!(dropped.target(90.0), 0.9);
        let inside = anchor().after(30.0, ENDS, Overshoot::Drop);
        assert_eq!(inside, anchor(), "a move inside the range keeps its anchor");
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
