//! Role: Mounting writes a host node's first properties and listener flags.

use std::panic::Location;

use kivact_engine::api::PropValue;
use kivact_runtime::Prop as InputProp;
use kivact_types::{IntrinsicSize, NodeId};

use super::editing;
use crate::view::descriptor::Mcx;
use crate::view::editing_data::EditorProps;
use crate::view::state::ViewState;
use crate::view::tree::Handlers;

/// The node's first write.
pub(super) struct FirstWrite {
    pub(super) exit_layout: crate::view::ExitLayout,
    pub(super) exit_complete: Option<kivact_runtime::Handler<()>>,
    pub(super) focusable_when_disabled: Option<InputProp<bool>>,
    pub(super) keeps_tab: Option<InputProp<bool>>,
    pub(super) roving_focus: Option<InputProp<kivact_engine::contract::RovingFocus>>,
    pub(super) hit_testable: Option<InputProp<bool>>,
    /// The accessibility actions the node offers, its own and its parts'.
    /// The final handlers (routed through the parts' defaults when the node has parts).
    pub(super) handlers: Handlers,
    pub(super) intrinsic: Option<IntrinsicSize>,
    /// The node has an explicit draw layer: its layout is observed for the layer's size.
    pub(super) observe_layout: bool,
    /// The engine reports the node's text sessions: it has a session handler
    /// or draws with its text layout.
    pub(super) report_session: bool,
    pub(super) editing: Option<EditorProps>,
}

/// Whether `handlers` is the default record: the node declared no handler.
fn is_default_handlers(handlers: &Handlers) -> bool {
    // Destructured so that a new field of `Handlers` must be listed here.
    let Handlers {
        activate,
        key,
        file,
        key_up,
        pointer,
        unhandled_pointer,
        secondary_context,
        wheel,
        ime,
        a11y,
        text,
        selection,
        edit_phase,
        image_error,
        scroll,
        layout,
    } = handlers;
    activate.is_none()
        && unhandled_pointer.is_none()
        && secondary_context.is_none()
        && text.is_none()
        && selection.is_none()
        && edit_phase.is_none()
        && image_error.is_none()
        && scroll.is_none()
        && layout.is_none()
        && a11y.is_empty()
        && key.is_empty()
        && file.is_empty()
        && key_up.is_empty()
        && pointer.is_empty()
        && wheel.is_empty()
        && ime.is_empty()
}

/// Stage 1: decide the listener flags from the final handlers, then write the node's first
/// properties (test id, role, focusable, hit_testable, actions, listeners, intrinsic size, text
/// editing). This is the only stage that borrows the engine tree for its writes at once.
pub(super) fn write(
    cx: &Mcx<'_>,
    id: NodeId,
    first: FirstWrite,
    site: Option<&'static Location<'static>>,
    at: &'static Location<'static>,
) {
    let FirstWrite {
        exit_layout,
        exit_complete,
        focusable_when_disabled,
        keeps_tab,
        roving_focus,
        hit_testable,
        handlers,
        intrinsic,
        observe_layout,
        report_session,
        editing,
    } = first;
    let listen_file = !handlers.file.is_empty();
    let listen_pointer = !handlers.pointer.is_empty()
        || handlers.unhandled_pointer.is_some()
        || handlers.secondary_context.is_some();
    let listen_wheel = !handlers.wheel.is_empty();
    {
        let writer = cx.rt.running_effect();
        let mut tree = ViewState::tree_mut(cx.rt);
        if let Some(n) = tree.get_mut(id) {
            n.at = site;
            n.exit_layout = exit_layout;
            if exit_complete.is_some() {
                n.rare_mut().exit_complete = exit_complete;
            }
            // A node that declared no handler keeps no record of them: an
            // observer added later creates it (`ViewNodes::handlers_mut`).
            if !is_default_handlers(&handlers) {
                n.handlers = Some(Box::new(handlers));
            }
        }
        if listen_file {
            tree.update(id, PropValue::ListenFile(true), writer);
        }
        if listen_pointer {
            tree.update(id, PropValue::ListenPointer(true), writer);
        }
        if listen_wheel {
            tree.update(id, PropValue::ListenWheel(true), writer);
        }
        if let Some(i) = intrinsic {
            tree.update(id, PropValue::Intrinsic(i), writer);
        }
        if observe_layout {
            tree.set_observe(id, true);
        }
    }
    if let Some(f) = roving_focus {
        cx.bind(id, f, PropValue::RovingFocus, at);
    }
    if let Some(f) = hit_testable {
        cx.bind(id, f, PropValue::HitTestable, at);
    }
    if let Some(f) = focusable_when_disabled {
        cx.bind(id, f, PropValue::FocusableWhenDisabled, at);
    }
    if let Some(f) = keeps_tab {
        cx.bind(id, f, PropValue::KeepsTab, at);
    }
    if let Some(props) = editing {
        editing::bind(cx, id, props, report_session, at);
    }
}
