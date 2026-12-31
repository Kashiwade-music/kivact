//! Role: The swipe handle: its phase, held state and the parts it drives.

use kivact_core::custom::{Part, PartState, clock_now, part};
use kivact_core::geometry::Rect;
use kivact_core::state::{
    Callback, IntoHandler, IntoValue, MachineHandle, Signal, Value, machine, memo, signal,
};
use kivact_core::view::{Handled, PointerEvent, PointerPhase};

use super::machine::{self, Event, Swipe};
use super::types::{SwipeDismissPolicy, SwipeInputs, SwipePhase};

/// The travel after which a finger on the surface swipes: the one after which
/// the content scrolls instead, so that a tap that moves a little stays a tap.
const SURFACE_SLOP: f64 = 8.0;

#[derive(Clone, Copy)]
pub struct SwipeDismissApi {
    session: MachineHandle<machine::Machine>,
    inputs: SwipeInputs,
    slop: f64,
    phase: Value<SwipePhase>,
    held: Value<bool>,
}
/// Create a swipe that calls `on_dismiss` once a release qualifies.
/// `rect` is the surface's rectangle. Setup only.
#[track_caller]
pub fn use_swipe_dismiss<M>(
    policy: SwipeDismissPolicy,
    rect: Value<Option<Rect>>,
    on_dismiss: impl IntoHandler<(), M>,
) -> SwipeDismissApi {
    let open = vec![0.0].into_value();
    use_swipe_between(policy, rect, open, signal(0), on_dismiss)
}
/// [`use_swipe_dismiss`] for a surface that also rests partly open. `rests`
/// says how far toward the edge the surface is pulled at each resting place,
/// and `at` is the place it rests in now. A release settles in the nearest
/// place and writes it to `at`, or dismisses when closed is nearer. Setup only.
#[track_caller]
pub fn use_swipe_between<M>(
    policy: SwipeDismissPolicy,
    rect: Value<Option<Rect>>,
    rests: Value<Vec<f64>>,
    at: Signal<usize>,
    on_dismiss: impl IntoHandler<(), M>,
) -> SwipeDismissApi {
    let on_dismiss = Callback::from_handler(on_dismiss.into_handler());
    let session = machine(
        Swipe::Rest,
        move || machine::Machine {
            policy,
            rect: rect.get(),
            rests: rests.get(),
            at: at.get(),
            now: clock_now(),
        },
        move |_, effect| match effect {
            machine::Effect::Dismiss => on_dismiss.call(()),
            machine::Effect::Settle(place) => at.set(place),
        },
    );
    let phase = memo(move || session.get().phase());
    let held = memo(move || !matches!(session.get().phase(), SwipePhase::Rest));
    SwipeDismissApi {
        session,
        inputs: policy.inputs,
        slop: policy.slop,
        phase,
        held,
    }
}
impl SwipeDismissApi {
    pub fn phase(self) -> Value<SwipePhase> {
        self.phase
    }
    /// True from a press through the drag and a dismissing release (a toast holds its timer).
    pub fn is_held(self) -> Value<bool> {
        self.held
    }
    /// The part the contact presses and moves: the toast card or the drawer's handle. Setup only.
    #[track_caller]
    pub fn control(self) -> Part<PartState> {
        let input = part(|input| input);
        Part::new(input.state(), move |host| {
            host.part(input).on_pointer(move |event: PointerEvent| {
                if !self.inputs.accepts(event.kind()) {
                    return Handled::No;
                }
                let followed = self.follows(&event);
                let handled = self.pointer(&event, self.slop);
                let follows = self.follows(&event);
                if matches!(event.phase(), PointerPhase::Down(_)) && follows {
                    // The grip is only for dragging: its press never scrolls.
                    event.capture();
                }
                // The surface around it does not follow the same contact.
                if followed || follows {
                    Handled::Yes
                } else {
                    handled
                }
            })
        })
    }
    /// The surface around the [`control`](Self::control), which a finger or a
    /// pen may swipe anywhere. A mouse is left to the content, to select its
    /// text; a finger that scrolls the content does not swipe, and one that
    /// moves a few pixels still taps. Setup only.
    #[track_caller]
    pub fn surface(self) -> Part<PartState> {
        let input = part(|input| input);
        Part::new(input.state(), move |host| {
            host.part(input)
                .on_unhandled_pointer(move |event: PointerEvent| {
                    if !SwipeInputs::TouchAndPen.accepts(event.kind()) {
                        return Handled::No;
                    }
                    self.pointer(&event, SURFACE_SLOP)
                })
        })
    }
    /// A part for a button inside the surface: its press never starts a swipe. Setup only.
    #[track_caller]
    pub fn protect(self) -> Part<PartState> {
        let input = part(|input| input);
        Part::new(input.state(), move |host| {
            host.part(input).on_pointer(move |event: PointerEvent| {
                if matches!(event.phase(), PointerPhase::Down(_)) {
                    self.session.send(Event::Protect(event.id()));
                }
                Handled::No
            })
        })
    }
    /// Whether a swipe follows the contact of `event`.
    fn follows(self, event: &PointerEvent) -> bool {
        self.session.state().with_untracked(|swipe| {
            matches!(
                swipe,
                Swipe::Pressed(contact) | Swipe::Dragging { contact, .. }
                    if contact.pointer == event.id()
            )
        })
    }
    fn pointer(self, event: &PointerEvent, slop: f64) -> Handled {
        let before = self.session.state().get_untracked();
        self.session.send(Event::Pointer {
            event: *event,
            slop,
        });
        let after = self.session.state().get_untracked();
        let pos = event.window_pos();
        if !pos.x.is_finite() || !pos.y.is_finite() || matches!(before, Swipe::Released { .. }) {
            return Handled::No;
        }
        let mine = |swipe: &Swipe| matches!(swipe, Swipe::Dragging { contact, .. } if contact.pointer == event.id());
        match event.phase() {
            PointerPhase::Move if mine(&after) => {
                if !mine(&before) {
                    // A button under the contact is dragged along, not
                    // pressed, and the content no longer scrolls.
                    event.suppress_activation();
                    event.capture();
                }
                Handled::Yes
            }
            PointerPhase::Up(_) if mine(&before) => Handled::Yes,
            _ => Handled::No,
        }
    }
}
