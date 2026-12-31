//! Role: Export public animation values and frame loops, and the endless loop.

use crate::platform::is_motion_reduced;
use kivact_runtime::{IntoValue, Value, effect, memo};

#[doc(inline)]
pub use kivact_runtime::{
    Animatable, Animated, At, Easing, FrameInfo, FrameLoop, FrameRate, Keyframe, Repeat, Retarget,
    Segment, Spring, Stagger, StaggerFrom, StepPosition, Timeline, TimelineTrack, Transition,
    animated, frame_loop, timeline,
};

/// A decorative motion that runs from `from` to `to` over and over while
/// `active`: a pulse, a blink, a band of light. Give it the `transition` of
/// one round.
///
/// It rests at `from` while `active` is false and while the user asks for
/// reduced motion, and asks for no frame then. Each start begins a new round.
/// Setup only.
///
/// ```ignore
/// use kivact::motion::{Easing, Transition, looping};
/// use kivact::prelude::*;
///
/// fn pulse(busy: Signal<bool>) -> impl IntoView {
///     let round = Transition::tween(600, Easing::EaseInOut).alternate();
///     let opacity = looping(1.0, 0.5, round, busy);
///     text("Working").style(move || style().opacity(opacity.get()))
/// }
/// ```
#[track_caller]
pub fn looping<T: Animatable + PartialEq>(
    from: T,
    to: T,
    transition: Transition,
    active: impl IntoValue<bool>,
) -> Value<T> {
    let active = active.into_value();
    let reduced = is_motion_reduced();
    let running = memo(move || active.get() && !reduced.get());
    let (rest, start) = (from.clone(), from.clone());
    // The target follows `running` even when both ends are the same value (a
    // round of keyframes), so that each start is a new run.
    let target = move || {
        if running.get() {
            to.clone()
        } else {
            from.clone()
        }
    };
    let motion = Animated::from(start, target, transition.repeat(Repeat::Forever));
    effect(move || {
        if !running.get() {
            motion.jump_to(rest.clone());
        }
    });
    motion.value()
}
