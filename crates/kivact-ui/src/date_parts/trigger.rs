//! Role: Preserve a caller-owned trigger for date-field dialog presentation.
use crate::control_semantics::either;
use kivact_core::state::Value;
use kivact_core::view::{Element, IntoView, NodeRef, View, node_ref};
pub(crate) struct AttachTrigger {
    attach: Box<dyn FnOnce(crate::Dialog, Option<Value<bool>>) -> View>,
    pub(crate) focus: NodeRef,
}
impl AttachTrigger {
    /// The trigger with `dialog`, disabled while `disabled` is on.
    pub(crate) fn view(self, dialog: crate::Dialog, disabled: Option<Value<bool>>) -> View {
        (self.attach)(dialog, disabled)
    }
}
pub(crate) enum FieldPresentation {
    Text,
    Trigger(AttachTrigger),
}
impl FieldPresentation {
    pub(crate) fn trigger<T: Element + IntoView + 'static>(trigger: T) -> Self {
        let focus = node_ref();
        Self::Trigger(AttachTrigger {
            focus,
            attach: Box::new(move |dialog, disabled| {
                let mut trigger = trigger.node_ref(focus);
                let own = trigger.node_mut().authored().disabled();
                dialog.attach(match either(own, disabled) {
                    Some(disabled) => trigger.disabled(disabled),
                    None => trigger,
                })
            }),
        })
    }
}
