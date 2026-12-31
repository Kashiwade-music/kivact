//! Role: Pointer routing retains adopted part identity while native capture runs.
//!
//! Each pointer has its own capture of the part it pressed (the engine
//! captures per pointer too), so two fingers on one node each keep their
//! own target. The part hover (`Enter`/`Leave` of a region) follows the
//! primary pointers only, like the engine's hover.

use std::rc::Rc;

use crate::view::element_data::{
    Capture, CaptureTarget, Gestures, PartCapture, PrimaryHover, Registry, Target, TargetId,
};
use crate::view::handler_layers::{EventHandlers, Layer, Source, deliver};
use crate::view::state::ViewState;
use crate::view::{Handled, MouseButton, PointerButtons, PointerEvent, PointerId, PointerPhase};

impl PointerEvent {
    pub(crate) fn from_routed(
        routed: kivact_engine::contract::Routed<kivact_types::PointerSample>,
        target_size: crate::geometry::Size,
    ) -> Self {
        Self {
            routed,
            capture_action,
            target_size,
        }
    }

    /// Keep this touch press routed to its control instead of starting native scrolling.
    /// Call during `Down` for controls that directly manipulate the same axis.
    pub fn reserve_touch_gesture(&self) {
        if self.kind() == crate::view::PointerKind::Touch
            && matches!(self.phase(), PointerPhase::Down(_))
            && let Some(runtime) = kivact_runtime::driver::Runtime::current()
        {
            ViewState::tree(&runtime)
                .engine()
                .reserve_touch_gesture(self.id());
        }
    }

    /// Suppress the click activation of this primary gesture on the node that
    /// handles it and on everything inside it.
    /// Call from a pointer handler when it takes over the press or drag.
    /// Keyboard and accessibility activations are independent.
    pub fn suppress_activation(&self) {
        if self.is_primary()
            && let Some(runtime) = kivact_runtime::driver::Runtime::current()
        {
            ViewState::tree(&runtime).engine().adopt_pointer_target(
                self.origin().node,
                self.origin().region,
                self.id(),
            );
        }
    }
}

fn capture_action(event: &PointerEvent, capture: bool) {
    if capture && matches!(event.phase(), PointerPhase::Up(_) | PointerPhase::Cancel) {
        return;
    }
    if let Some(runtime) = kivact_runtime::driver::Runtime::current() {
        let before = ViewState::tree(&runtime)
            .reader()
            .pointer_capture(event.id());
        ViewState::tree(&runtime).engine().set_pointer_capture(
            event.origin().node,
            event.id(),
            capture,
        );
        if !capture
            && before == Some(event.origin().node)
            && ViewState::tree(&runtime)
                .reader()
                .pointer_capture(event.id())
                != before
        {
            crate::view::requests::request_pointer_release(
                &runtime,
                event.origin().node,
                event.id(),
            );
        }
    }
}

impl Gestures {
    fn capture(&mut self, pointer: PointerId) -> Option<&mut Capture> {
        self.captures.iter_mut().find(|c| c.pointer == pointer)
    }
}

impl PartCapture {
    fn target(&self, registry: &Registry) -> Option<Rc<Target>> {
        match self {
            Self::None => None,
            Self::Captured {
                target: CaptureTarget::Part(target) | CaptureTarget::Fallback { target, .. },
                ..
            } => Some(target.clone()),
            Self::Captured {
                target: CaptureTarget::Region(region),
                ..
            } => registry.lookup(*region),
        }
    }

    fn fallback(&self) -> Option<MouseButton> {
        match self {
            Self::Captured {
                target: CaptureTarget::Fallback { button, .. },
                ..
            } => Some(*button),
            Self::None | Self::Captured { .. } => None,
        }
    }

    fn finish_fallback(&mut self) {
        if let Self::Captured { target, .. } = self
            && let CaptureTarget::Fallback { target: part, .. } = target
        {
            *target = CaptureTarget::Part(part.clone());
        }
    }
}

fn event_for(mut event: PointerEvent, target: &Target, phase: PointerPhase) -> PointerEvent {
    event.routed.input.phase = phase;
    let region = target.region();
    if let Some(route) = &mut event.routed.target {
        route.region = region;
    }
    if phase == PointerPhase::Cancel {
        event.routed.input.buttons = PointerButtons::NONE;
    }
    event
}

/// The state observations of `target`, while it is alive. They cannot fail
/// or consume.
fn observe(target: &Target, event: PointerEvent) {
    let live = || target.live();
    let observed = Source::new(&target.handlers.pointer, &[Layer::Observer], &live);
    let _ = deliver(&[observed], &event);
}

/// The defaults of the parts attached to `target`. A disabled target still
/// gets the events that end a hover or a gesture.
fn default(target: &Target, event: PointerEvent) -> crate::Result<Handled> {
    let admit = || {
        target.live()
            && (target.enabled()
                || matches!(event.phase(), PointerPhase::Cancel | PointerPhase::Leave))
    };
    let defaults = Source::new(&target.handlers.pointer, &[Layer::PartDefault], &admit);
    deliver(&[defaults], &event)
}

/// The node's fallback for region input.
fn fallback(root: &Target, event: PointerEvent) -> crate::Result<Handled> {
    let admit =
        || root.live() && (root.enabled() || event.routed.input.phase == PointerPhase::Cancel);
    let fallback = Source::new(&root.handlers.pointer, &[Layer::RegionDefault], &admit);
    deliver(&[fallback], &event)
}

/// End the gestures that target `id`: its hover, and the captures it holds.
pub(super) fn cancel(registry: &Registry, id: TargetId) {
    let root = &*registry.root;
    let of_id = |target: &Option<Rc<Target>>| target.as_ref().is_some_and(|target| target.id == id);
    let (captured, hovered, last) = {
        let mut gestures = registry.gestures.borrow_mut();
        let mut captured = Vec::new();
        for capture in &mut gestures.captures {
            if let Some(target) = capture
                .state
                .target(registry)
                .filter(|target| target.id == id)
            {
                let ends_fallback = capture.state.fallback().is_some();
                capture.state = PartCapture::None;
                captured.push((target, capture.last, capture.pointer, ends_fallback));
            }
        }
        let hovered = match &mut gestures.hover {
            PrimaryHover::Inside(target) if of_id(target) => target.take(),
            _ => None,
        };
        (captured, hovered, gestures.last)
    };
    let report = |target: &Target, result: crate::Result<Handled>| {
        if let Err(error) = result
            && let Some(runtime) = target.runtime.upgrade()
        {
            runtime.report(Some(target.owner), error);
        }
    };
    if let (Some(target), Some(event)) = (hovered, last) {
        let event = event_for(event, &target, PointerPhase::Leave);
        observe(&target, event);
        report(&target, default(&target, event));
    }
    for (target, event, pointer, cancel_fallback) in captured {
        let event = event_for(event, &target, PointerPhase::Cancel);
        observe(&target, event);
        report(&target, default(&target, event));
        if cancel_fallback {
            report(root, fallback(root, event));
            // The gesture ended without a release: its click activates
            // whatever the pointer presses next.
            forget_adoption(registry, pointer);
        }
    }
}

/// The pointer's gesture no longer holds its adoption of the click.
fn forget_adoption(registry: &Registry, pointer: PointerId) {
    if let Some(runtime) = registry.root.runtime.upgrade() {
        ViewState::tree(&runtime)
            .engine()
            .forget_adopted_pointer(pointer);
    }
}

/// Caller callbacks retain native hit identity; part defaults get gesture identity.
/// `own` holds the node's callers and `on_pointer_default` handlers, which see
/// every pointer event that reaches the node. Each logical event (a hover
/// transition, then the raw event) is delivered to the observers and then to
/// the defaults of its own target; only the raw event's answer decides whether
/// the node's fallback for region input runs.
pub(super) fn route(
    registry: Rc<Registry>,
    own: EventHandlers<PointerEvent>,
) -> EventHandlers<PointerEvent> {
    EventHandlers::router(move |event: PointerEvent| {
        let root = &registry.root;
        let mut transitions = Vec::new();
        let (target, delivery) = select_pointer(&registry, event, &mut transitions);
        let result = deliver_pointer(
            &registry,
            &own,
            event,
            target.as_ref(),
            delivery,
            transitions,
        );
        cleanup_release(&registry, event);
        // Consuming a terminal event cannot leave an adopted fallback gesture open.
        if delivery.finishes_fallback() && !matches!(&result, Ok((_, FinishReached(true)))) {
            let mut cancelled = event;
            cancelled.routed.input.phase = PointerPhase::Cancel;
            cancelled.routed.input.buttons = PointerButtons::NONE;
            if let Some(target) = &target {
                cancelled = event_for(cancelled, target, PointerPhase::Cancel);
            }
            if let Err(error) = fallback(root, cancelled)
                && let Some(runtime) = root.runtime.upgrade()
            {
                runtime.report(Some(root.owner), error);
            }
        }
        result.map(|(handled, _)| handled)
    })
}

fn select_pointer(
    registry: &Registry,
    event: PointerEvent,
    transitions: &mut Vec<(Rc<Target>, PointerPhase)>,
) -> (Option<Rc<Target>>, Delivery) {
    let mut gestures = registry.gestures.borrow_mut();
    if event.origin().node != registry.node {
        (None, Delivery::NoRaw)
    } else {
        let finish_fallback = gestures.capture(event.id()).is_some_and(|capture| {
            capture.state.fallback().is_some_and(|button| {
                event.routed.input.phase == PointerPhase::Cancel
                    || matches!(event.phase(), PointerPhase::Up(press) if press.button == button)
            })
        });
        if finish_fallback && let Some(capture) = gestures.capture(event.id()) {
            capture.state.finish_fallback();
        }
        let captured = gestures.capture(event.id()).is_some();
        if let Some(capture) = gestures.capture(event.id()) {
            capture.last = event;
        }
        let hovered = hover_pointer(registry, &mut gestures, event, captured, transitions);
        if let PointerPhase::Down(press) = event.phase() {
            let button = press.button;
            if let Some(capture) = gestures.capture(event.id()) {
                if let PartCapture::Captured { buttons, .. } = &mut capture.state {
                    *buttons = buttons.with(button, true);
                }
            } else {
                let state = hovered
                    .as_ref()
                    .map(|target| PartCapture::Captured {
                        target: target
                            .region()
                            .map(CaptureTarget::Region)
                            .unwrap_or_else(|| CaptureTarget::Part(target.clone())),
                        buttons: PointerButtons::NONE.with(button, true),
                    })
                    .unwrap_or_default();
                gestures.captures.push(Capture {
                    pointer: event.id(),
                    state,
                    last: event,
                });
            }
        }
        let target = match gestures.capture(event.id()) {
            Some(capture) => capture.state.target(registry),
            None => hovered.clone(),
        };
        if let PointerPhase::Up(press) = event.phase()
            && let Some(capture) = gestures.capture(event.id())
        {
            let empty = match &mut capture.state {
                PartCapture::Captured { buttons, .. } => {
                    *buttons = buttons.with(press.button, false);
                    buttons.is_empty()
                }
                PartCapture::None => event.routed.input.buttons.is_empty(),
            };
            if empty {
                gestures.captures.retain(|c| c.pointer != event.id());
            }
        } else if event.routed.input.phase == PointerPhase::Cancel {
            gestures.captures.retain(|c| c.pointer != event.id());
        }
        let delivery = if matches!(event.phase(), PointerPhase::Enter | PointerPhase::Leave) {
            Delivery::NoRaw
        } else if finish_fallback {
            Delivery::RawFinishingFallback
        } else {
            Delivery::Raw
        };
        (target, delivery)
    }
}

fn hover_pointer(
    registry: &Registry,
    gestures: &mut Gestures,
    event: PointerEvent,
    captured: bool,
    transitions: &mut Vec<(Rc<Target>, PointerPhase)>,
) -> Option<Rc<Target>> {
    let root = &registry.root;
    let under = |inside: bool| -> Option<Rc<Target>> {
        if !inside {
            return None;
        }
        match event.region() {
            Some(id) => registry.lookup(id).filter(|target| target.enabled()),
            None => root.enabled().then(|| root.clone()),
        }
    };
    // A pointer that is not primary hovers no part.
    if event.is_primary() {
        gestures.last = Some(event);
        let was_inside = matches!(gestures.hover, PrimaryHover::Inside(_));
        let inside = match event.phase() {
            PointerPhase::Enter => true,
            PointerPhase::Leave | PointerPhase::Cancel => false,
            PointerPhase::Move | PointerPhase::Down(_) if !captured => true,
            _ => was_inside,
        };
        let hovered = under(inside);
        let previous = match std::mem::take(&mut gestures.hover) {
            PrimaryHover::Inside(target) => target,
            PrimaryHover::Outside => None,
        };
        if previous.as_ref().map(|target| target.id) != hovered.as_ref().map(|target| target.id) {
            if let Some(previous) = previous {
                transitions.push((previous, PointerPhase::Leave));
            }
            if let Some(next) = &hovered {
                transitions.push((next.clone(), PointerPhase::Enter));
            }
        }
        gestures.hover = if inside {
            PrimaryHover::Inside(hovered.clone())
        } else {
            PrimaryHover::Outside
        };
        hovered
    } else {
        under(matches!(
            event.phase(),
            PointerPhase::Down(_) | PointerPhase::Move
        ))
    }
}

fn adopt_fallback(registry: &Registry, target: &Rc<Target>, event: PointerEvent) {
    let root = &registry.root;
    if let PointerPhase::Down(press) = event.phase() {
        let button = press.button;
        if let PartCapture::Captured {
            target: captured, ..
        } = &mut registry
            .gestures
            .borrow_mut()
            .capture(event.id())
            .expect("invariant: a press creates its pointer's capture")
            .state
        {
            *captured = CaptureTarget::Fallback {
                button,
                target: target.clone(),
            };
        }
        // Only a primary pointer's press can activate, so
        // only its gesture declines the activation. The
        // engine remembers it until the click is answered.
        if button == MouseButton::Primary
            && event.is_primary()
            && let Some(region) = target.region()
            && let Some(runtime) = root.runtime.upgrade()
        {
            ViewState::tree(&runtime)
                .engine()
                .adopt_pointer(registry.node, region, event.id());
        }
    }
}

/// What the raw event is delivered for, and whether it finishes an adopted
/// fallback gesture.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Delivery {
    /// No raw event (a hover transition only).
    NoRaw,
    /// The raw event, with no adopted fallback to finish.
    Raw,
    /// The raw event that finishes the adopted fallback of its gesture.
    RawFinishingFallback,
}

impl Delivery {
    /// Whether the raw event is delivered (not only the hover transitions).
    fn delivers_raw(self) -> bool {
        self != Self::NoRaw
    }

    /// Whether this event finishes the gesture's adopted fallback.
    fn finishes_fallback(self) -> bool {
        self == Self::RawFinishingFallback
    }
}

/// Whether the finishing fallback ran for the event.
struct FinishReached(bool);

fn deliver_pointer(
    registry: &Registry,
    own: &EventHandlers<PointerEvent>,
    event: PointerEvent,
    target: Option<&Rc<Target>>,
    delivery: Delivery,
    transitions: Vec<(Rc<Target>, PointerPhase)>,
) -> crate::Result<(Handled, FinishReached)> {
    let deliver_raw = delivery.delivers_raw();
    let root = &registry.root;

    // State always sees both logical hover transitions and gesture updates,
    // even when a caller consumes the original native event or returns an error.
    for (target, phase) in &transitions {
        observe(target, event_for(event, target, *phase));
    }
    if deliver_raw && let Some(target) = target {
        observe(target, event_for(event, target, event.phase()));
    }
    let mut handled = own.deliver(event)?;
    if handled == Handled::Yes {
        return Ok((Handled::Yes, FinishReached(false)));
    }
    for (target, phase) in transitions {
        handled = handled.and(default(&target, event_for(event, &target, phase))?);
    }
    let raw_handled = if deliver_raw && let Some(target) = target {
        default(target, event_for(event, target, event.phase()))?
    } else {
        Handled::No
    };
    handled = handled.and(raw_handled);
    // Only explicitly opted-in defaults receive unhandled region input
    // (a prevented default still continues to them).
    if raw_handled != Handled::Yes
        && deliver_raw
        && event.origin().node == registry.node
        && target
            .as_ref()
            .is_some_and(|target| target.region().is_some() && target.enabled())
    {
        let target = target
            .as_ref()
            .expect("invariant: a live region target was checked");
        let event = event_for(event, target, event.phase());
        let result = fallback(root, event)?;
        handled = handled.and(result);
        if result == Handled::Yes {
            adopt_fallback(registry, target, event);
            return Ok((Handled::Yes, FinishReached(true)));
        }
        return Ok((handled, FinishReached(true)));
    }
    Ok((handled, FinishReached(false)))
}

fn cleanup_release(registry: &Registry, event: PointerEvent) {
    let root = &registry.root;
    // Cleanup follows defaults even if one callback both captures and releases.
    // Queued input's final Up does not create an explicit release request.
    if let Some(runtime) = root.runtime.upgrade()
        && crate::view::requests::take_pointer_release(&runtime, registry.node, event.id())
    {
        let released = {
            let mut gestures = registry.gestures.borrow_mut();
            let index = gestures
                .captures
                .iter()
                .position(|capture| capture.pointer == event.id());
            index.map(|index| gestures.captures.remove(index))
        };
        if let Some(capture) = released
            && let Some(target) = capture.state.target(registry)
        {
            let cancelled = event_for(event, &target, PointerPhase::Cancel);
            observe(&target, cancelled);
            if let Err(error) = default(&target, cancelled) {
                runtime.report(Some(target.owner), error);
            }
            if capture.state.fallback().is_some() {
                if let Err(error) = fallback(root, cancelled) {
                    runtime.report(Some(root.owner), error);
                }
                forget_adoption(registry, event.id());
            }
        }
    }
}
