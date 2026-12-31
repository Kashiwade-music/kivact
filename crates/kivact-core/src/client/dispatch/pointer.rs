//! Role: Pointer, wheel, hover, file-drop and activation events.

use kivact_engine::contract::HostEvent;
use kivact_runtime::driver::Runtime;
use kivact_style::draw::RegionId;
use kivact_types::{FilePhase, NodeId, Point};

use super::common::{admitted, handler, is_disabled, node_owner, run_handler, stale};
use crate::view::input::{Handled, PointerEvent, WheelEvent};
use crate::view::requests;
use crate::view::state::ViewState;

pub(super) fn activate(rt: &Runtime, id: NodeId, region: Option<RegionId>) -> bool {
    if is_disabled(rt, id) {
        return false;
    }
    let Some(h) = handler(rt, id, |h| h.activate.clone()) else {
        return false;
    };
    let outcome = run_handler(rt, node_owner(rt, id), || h.call(region));
    crate::view::devtools_hooks::handler_ran(rt, id, "on_press", outcome);
    true
}

/// Run the default action of `target` that `NodeRef::activate` asked for,
/// as a click would, if it is still mounted and admitted by the open modal.
pub(crate) fn run_activation(rt: &Runtime, target: kivact_types::FocusTarget) {
    let in_scope = ViewState::tree(rt).reader().in_modal_scope(target.node);
    if ViewState::tree(rt).get(target.node).is_none() || !in_scope {
        return;
    }
    activate(rt, target.node, target.region);
}

pub(super) fn pointer(
    rt: &Runtime,
    host_event: &HostEvent,
    routed: kivact_engine::contract::Routed<kivact_types::PointerSample>,
) {
    let Some(target) = routed.target else {
        return;
    };
    let node = target.node;
    if ViewState::tree(rt).get(node).is_none() {
        return stale(rt, "pointer", node);
    }
    if !admitted(rt, host_event, "pointer", node) {
        return;
    }
    let event = routed.input;
    let e = PointerEvent::from_routed(routed, target_size(rt, node));
    let found = {
        let tree = ViewState::tree(rt);
        let stop = tree.modal_boundary(node);
        tree.find_up(node, stop, |n| {
            n.handlers.as_ref().and_then(|h| h.pointer.if_set())
        })
    };
    if let Some((id, h)) = found
        && (!is_disabled(rt, id)
            || matches!(
                event.phase,
                kivact_types::PointerPhase::Enter
                    | kivact_types::PointerPhase::Leave
                    | kivact_types::PointerPhase::Cancel
            ))
    {
        let handled = run_handler(rt, node_owner(rt, id), || h.deliver(e));
        crate::view::devtools_hooks::handler_ran(rt, id, "on_pointer", handled);
        requests::clear_pointer_releases(rt);
        if handled != Some(Handled::No) {
            return;
        }
    }
    if offer_unhandled(rt, e) != Handled::No {
        return;
    }
    if matches!(
        e.phase(),
        crate::view::PointerPhase::Down(press) | crate::view::PointerPhase::Up(press)
            if press.button == crate::view::MouseButton::Secondary
    ) {
        let fallback = {
            let tree = ViewState::tree(rt);
            let stop = tree.modal_boundary(node);
            tree.find_up(node, stop, |n| {
                n.handlers
                    .as_ref()
                    .and_then(|h| h.secondary_context.clone())
            })
        };
        if let Some((id, handler)) = fallback
            && !is_disabled(rt, id)
        {
            run_handler(rt, node_owner(rt, id), || handler.call(e));
        }
    }
}

fn target_size(rt: &Runtime, node: NodeId) -> kivact_types::Size {
    ViewState::tree(rt)
        .reader()
        .box_model(node)
        .map(|b| kivact_types::Size::new(b.border.width, b.border.height))
        .unwrap_or_default()
}

/// Offer `event`, which its receiver left unhandled, to the
/// `on_unhandled_pointer` handlers from the receiver outward, in the modal
/// the receiver is in. One that captures the pointer takes the gesture over:
/// the receiver then gets a `Cancel`. Enter and leave stay with the receiver.
fn offer_unhandled(rt: &Runtime, event: PointerEvent) -> Handled {
    use kivact_types::PointerPhase;
    if matches!(event.phase(), PointerPhase::Enter | PointerPhase::Leave) {
        return Handled::No;
    }
    let receiver = event.origin().node;
    let stop = ViewState::tree(rt).modal_boundary(receiver);
    let mut from = Some(receiver);
    while let Some(start) = from {
        let found = ViewState::tree(rt).find_up(start, stop, |n| {
            n.handlers
                .as_ref()
                .and_then(|h| h.unhandled_pointer.clone())
        });
        let Some((id, handler)) = found else {
            break;
        };
        if !is_disabled(rt, id) {
            let handled = run_handler(rt, node_owner(rt, id), || {
                handler.call(event_at(rt, event, id))
            });
            crate::view::devtools_hooks::handler_ran(rt, id, "on_unhandled_pointer", handled);
            requests::clear_pointer_releases(rt);
            let holder = ViewState::tree(rt).reader().pointer_capture(event.id());
            if id != receiver && holder == Some(id) {
                cancel_receiver(rt, event);
            }
            if handled != Some(Handled::No) {
                return handled.unwrap_or(Handled::Yes);
            }
        }
        from = (Some(id) != stop)
            .then(|| ViewState::tree(rt).reader().parent(id))
            .flatten();
    }
    Handled::No
}

/// `event` as the node `id` sees it.
fn event_at(rt: &Runtime, event: PointerEvent, id: NodeId) -> PointerEvent {
    let mut routed = event.routed;
    if event.origin().node != id {
        routed.target = Some(kivact_engine::contract::RouteTarget {
            node: id,
            region: None,
        });
        routed.local = ViewState::tree(rt)
            .reader()
            .local_point(id, event.window_pos());
    }
    PointerEvent::from_routed(routed, target_size(rt, id))
}

/// Tell the receiver of `event` that another node took its gesture over.
fn cancel_receiver(rt: &Runtime, mut event: PointerEvent) {
    event.routed.input.phase = kivact_types::PointerPhase::Cancel;
    event.routed.input.buttons = kivact_types::PointerButtons::NONE;
    let found = {
        let tree = ViewState::tree(rt);
        let node = event.origin().node;
        tree.find_up(node, tree.modal_boundary(node), |n| {
            n.handlers.as_ref().and_then(|h| h.pointer.if_set())
        })
    };
    if let Some((id, handler)) = found {
        run_handler(rt, node_owner(rt, id), || handler.deliver(event));
    }
}

pub(super) fn wheel(
    rt: &Runtime,
    host_event: &HostEvent,
    routed: kivact_engine::contract::Routed<kivact_types::WheelInput>,
) {
    let Some(target) = routed.target else {
        return;
    };
    let node = target.node;
    let delta = routed.input.delta;
    if ViewState::tree(rt).get(node).is_none() {
        return stale(rt, "wheel", node);
    }
    if !admitted(rt, host_event, "wheel", node) {
        return;
    }
    let e = WheelEvent { routed };
    let stop = ViewState::tree(rt).modal_boundary(node);
    let mut cur = Some(node);
    let mut handled = Handled::No;
    while let Some(id) = cur {
        let h = handler(rt, id, |h| h.wheel.if_set());
        if let Some(h) = h
            && !is_disabled(rt, id)
        {
            let outcome = run_handler(rt, node_owner(rt, id), || h.deliver(e));
            crate::view::devtools_hooks::handler_ran(rt, id, "on_wheel", outcome);
            handled = handled.and(outcome.unwrap_or(Handled::Yes));
            if handled == Handled::Yes {
                break;
            }
        }
        if Some(id) == stop {
            break; // wheels do not leave an open modal
        }
        cur = ViewState::tree(rt).reader().parent(id);
    }
    if handled == Handled::No && ViewState::tree(rt).get(node).is_some() {
        // Default action: the host continues its native scroll
        // from the listener upward (it never scrolls past a wheel
        // listener on its own, so `Handled::Yes` and
        // `Handled::PreventDefault` really stop it, nor out of an
        // open modal the listener lies in).
        ViewState::tree(rt).engine().scroll_by(node, delta);
    }
}

pub(super) fn file(
    rt: &Runtime,
    host_event: &HostEvent,
    node: NodeId,
    phase: FilePhase,
    files: &[std::path::PathBuf],
    window_pos: Point,
) {
    if ViewState::tree(rt).get(node).is_none() || !admitted(rt, host_event, "file", node) {
        return;
    }
    let stop = ViewState::tree(rt).modal_boundary(node);
    let found = ViewState::tree(rt).find_up(node, stop, |n| {
        n.handlers.as_ref().and_then(|h| h.file.if_set())
    });
    if let Some((id, handler)) = found {
        let local = ViewState::tree(rt).reader().local_point(id, window_pos);
        let event = crate::view::FileEvent {
            phase,
            files: files.to_vec(),
            pos: local,
            window_pos,
        };
        run_handler(rt, node_owner(rt, id), || handler.deliver(event));
    }
}

pub(super) fn activate_event(
    rt: &Runtime,
    host_event: &HostEvent,
    node: NodeId,
    region: Option<RegionId>,
    pointer: Option<kivact_engine::contract::Routed<kivact_types::PointerSample>>,
) {
    if pointer
        .and_then(|route| route.activation)
        .is_some_and(|activation| activation.0)
    {
        return;
    }
    if ViewState::tree(rt).get(node).is_none() {
        return stale(rt, "activate", node);
    }
    if !admitted(rt, host_event, "activate", node) {
        return;
    }
    activate(rt, node, region);
}

pub(super) fn hover_changed(
    rt: &Runtime,
    window: kivact_types::WindowId,
    node: Option<kivact_types::FocusTarget>,
) {
    crate::view::hover::set_hovered(rt, window, node);
}
