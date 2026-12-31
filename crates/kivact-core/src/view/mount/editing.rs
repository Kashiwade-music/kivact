//! Role: Mounting wires a node's text editing callbacks and binds its editing data.

use kivact_engine::api::PropValue;

use crate::view::descriptor::Mcx;
use crate::view::editing_data::EditorProps;
use crate::view::state::ViewState;
use kivact_runtime::Prop as InputProp;
use kivact_runtime::driver::EffectKind;
use kivact_types::NodeId;
use std::panic::Location;
use std::rc::Rc;

/// Write the editing payload of a text-editing node and bind its values.
///
/// `report_session`: the node has a session handler (`TextEditing::on_selection_change`), so the engine
/// reports the selection sessions.
pub(super) fn bind(
    cx: &Mcx<'_>,
    id: NodeId,
    editing: EditorProps,
    report_session: bool,
    at: &'static Location<'static>,
) {
    use kivact_editing::{EditBehavior, EditOutcome};
    use kivact_engine::contract::EditingData;
    // The owner keeps the author's function; the engine, which may drop
    // its copy while its tree is borrowed, calls it through a `SyncHook`
    // (a panic propagates through the engine and ends the App).
    let behavior = editing.behavior.map(|f| {
        let (hook, hooked) = crate::view::sync_hook::SyncHook::new(cx.owner, (), f);
        cx.owner.on_cleanup(move || drop(hooked));
        EditBehavior::new(move |state, request, context| {
            hook.call(|(), f| f(state, request, context))
                .unwrap_or(EditOutcome::NotEditing)
        })
    });
    cx.update(
        id,
        PropValue::Editing(Some(EditingData {
            behavior,
            report_session: report_session.then_some(true),
            ..EditingData::default()
        })),
    );
    for bind in [editing.highlight, editing.decorations]
        .into_iter()
        .flatten()
    {
        bind(crate::view::editing_data::HighlightAt {
            rt: cx.rt.clone(),
            owner: cx.owner,
            theme: cx.theme(),
            id,
            at,
        });
    }
    cx.update(id, PropValue::Multiline(editing.multiline));
    if let Some(value) = editing.line_layout {
        cx.bind(id, value, PropValue::EditLineLayout, at);
    }
    if editing.report_text {
        cx.update(id, PropValue::ReportText(true));
    }
    bind_value(cx, id, editing.value, at);
    if let Some(keys) = editing.forward_keys {
        cx.bind(id, keys, PropValue::ForwardKeys, at);
    }
    if let Some(value) = editing.purpose {
        cx.bind(id, value, PropValue::InputPurpose, at);
    }
    if let Some(value) = editing.read_only {
        cx.bind(id, value, PropValue::ReadOnly, at);
    }
    if let Some(value) = editing.max_length {
        cx.bind(id, value, PropValue::MaxLength, at);
    }
    if let Some(value) = editing.placeholder {
        cx.bind(id, value, PropValue::Placeholder, at);
    }
}

/// Bind the text. A write after the mount tells the readers of the shaped text.
fn bind_value(cx: &Mcx<'_>, id: NodeId, text: InputProp<Rc<str>>, at: &'static Location<'static>) {
    if let Some(text) = text.fixed() {
        cx.update(id, PropValue::InputValue(text));
        return;
    }
    let weak = cx.weak();
    cx.effect(EffectKind::Render, at, move || {
        let text = text.get();
        if let Some(rt) = weak.upgrade() {
            let writer = rt.running_effect();
            ViewState::tree_mut(&rt).write_input_value(id, text, writer);
        }
    });
}

/// Stage 6: bind the IME session of a node that edits its own text. It
/// follows the draw stage, so a session read in the same turn sees what the
/// node's drawing made (a caret rectangle taken from the paragraph it drew).
pub(super) fn bind_session(
    cx: &Mcx<'_>,
    id: NodeId,
    session: crate::view::ime_session::ImeSession,
    at: &'static Location<'static>,
) {
    use kivact_engine::contract::ImeSessionProps;
    let weak = cx.weak();
    cx.effect(kivact_runtime::driver::EffectKind::Render, at, move || {
        let value = ImeSessionProps {
            text: session.text.get(),
            selection: session.selection.get(),
            caret: session.caret.get(),
            purpose: session.purpose.get(),
        };
        if let Some(rt) = weak.upgrade() {
            crate::view::state::ViewState::tree_mut(&rt).update(
                id,
                PropValue::ImeSession(value),
                rt.running_effect(),
            );
        }
    });
}
