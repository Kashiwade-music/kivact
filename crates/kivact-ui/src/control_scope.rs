//! Role: What the closest group tells its controls, and how a popup leaves it.
//!
//! A button group and an input group change how the controls inside them look
//! and which name they take. Each control asks for the closest group only, so
//! a control in an input group in a button group follows the input group. A
//! popup that opens from inside a group is not part of it: it builds its
//! content in [`leave_groups`]. A disabled group disables every control inside
//! it, however deep. A choice card (a field or an option that is
//! pressed as a whole) is a scope too: it shows the focus of its control.

use crate::button_group::look::ButtonGroupMemberState;
use crate::control_semantics::{ControlSemantics, either};
use crate::control_size::{outer_control_size, provide_control_size};
use crate::input_group::context::{Adornment, InputGroupContext};
use crate::input_group::look::InputGroupState;
use crate::presence::Presence;
use kivact_core::custom::Caller;
use kivact_core::state::{Value, provide, try_use_context};
use kivact_core::view::{IntoView, View, ViewFn};

/// The closest group around a control.
#[derive(Clone)]
pub(crate) enum ControlScope {
    /// No group.
    Free,
    /// A child of a button group.
    ButtonGroup {
        member: Value<ButtonGroupMemberState>,
        /// The button groups among the children.
        groups: Presence,
    },
    /// Inside an input group.
    InputGroup(InputGroupContext),
    /// The control of a choice card, which shows the focus for it.
    ChoiceCard,
}

/// The closest group around the place that asks.
pub(crate) fn control_scope() -> ControlScope {
    try_use_context::<ControlScope>().unwrap_or(ControlScope::Free)
}

/// Build `content` in `scope`.
pub(crate) fn provide_control_scope<V: IntoView>(
    scope: ControlScope,
    content: impl FnOnce() -> V + 'static,
) -> View {
    provide(scope, content)
}

/// Whether a group around a control is disabled.
#[derive(Clone, Copy)]
struct GroupDisabled(Option<Value<bool>>);

/// Build the content of a group whose controls are disabled while `disabled` is on.
pub(crate) fn provide_group_disabled<V: IntoView>(
    disabled: Option<Value<bool>>,
    content: impl FnOnce() -> V + 'static,
) -> View {
    provide(GroupDisabled(either(group_disabled(), disabled)), content)
}

/// Whether a group around the place that asks is disabled.
pub(crate) fn group_disabled() -> Option<Value<bool>> {
    try_use_context::<GroupDisabled>().and_then(|group| group.0)
}

/// Whether a control is disabled by its caller or by a group around it. A
/// component whose behavior asks for the flag gives it this one.
pub(crate) fn control_disabled(caller: &Caller) -> Option<Value<bool>> {
    either(caller.disabled(), group_disabled())
}

/// Whether a control is marked invalid by its caller, or else by the input
/// group whose value it edits.
pub(crate) fn control_invalid(caller: &Caller) -> Option<Value<bool>> {
    caller
        .invalid()
        .or_else(|| input_group().and_then(|group| group.semantics().invalid))
}

/// What the groups around a control say of it.
impl ControlSemantics {
    /// What a component writes on its root when the root is the control: the
    /// name and what the groups add. The caller's own marks are on the root
    /// already, and they win.
    pub(crate) fn beside_caller(&self, what: &str, caller: &Caller) -> Self {
        let group = input_group().map(|group| group.semantics());
        let group = group.unwrap_or_default();
        let own = |flag: Option<Value<bool>>, group: Option<Value<bool>>| match flag {
            Some(_) => None,
            None => group,
        };
        let added = Self {
            name: self
                .name
                .or_else(|| group.name.filter(|_| !self.is_named())),
            labelled_by: if self.is_named() {
                Vec::new()
            } else {
                group.labelled_by.clone()
            },
            described_by: group.described_by.clone(),
            required: own(self.required, group.required),
            invalid: own(self.invalid, group.invalid),
            disabled: group_disabled(),
        };
        if self.is_named() {
            added
        } else {
            added.named(what, caller.at())
        }
    }

    /// What the control inside the component's root is marked with when no
    /// group reaches it: what the caller says and what the groups add.
    pub(crate) fn with_groups(self, what: &str, caller: &Caller) -> Self {
        let added = self.beside_caller(what, caller);
        Self {
            name: added.name,
            labelled_by: [self.labelled_by, added.labelled_by].concat(),
            described_by: [self.described_by, added.described_by].concat(),
            required: self.required.or(added.required),
            invalid: self.invalid.or(added.invalid),
            disabled: either(self.disabled, added.disabled),
        }
    }

    /// What a component hands to a standard control inside it, which asks the
    /// groups for the rest itself.
    pub(crate) fn for_inner_control(mut self, what: &str, caller: &Caller) -> Self {
        if !self.is_named() {
            self.name = input_group().and_then(|group| group.semantics.name);
        }
        self.named(what, caller.at())
    }
}

/// Build the content of a popup: no group around its trigger reaches it, and
/// its controls have the size they have outside those groups.
pub(crate) fn leave_groups<V: IntoView>(content: impl FnOnce() -> V + 'static) -> View {
    let size = outer_control_size();
    provide(ControlScope::Free, move || {
        provide(GroupDisabled(None), move || {
            provide_control_size(size, content)
        })
    })
}

/// The view of a popup's slot, built with [`leave_groups`].
pub(crate) fn outside_groups(slot: &ViewFn) -> View {
    let slot = slot.clone();
    leave_groups(move || slot.call(()))
}

/// Whether the control being set up is the control of a choice card.
pub(crate) fn in_choice_card() -> bool {
    matches!(control_scope(), ControlScope::ChoiceCard)
}

/// Tell the input group that an adornment holds the button being set up.
pub(crate) fn join_adornment_as_button() {
    if let Some(adornment) = adornment() {
        adornment.buttons.join();
    }
}

/// Tell the input group that an adornment holds the key cap being set up.
pub(crate) fn join_adornment_as_kbd() {
    if let Some(adornment) = adornment() {
        adornment.kbds.join();
    }
}

fn adornment() -> Option<Adornment> {
    input_group().and_then(|group| group.adornment)
}

/// Observe the closest input group's actual input, focus and layout facts: `None`
/// outside an [`input_group`](crate::input_group) and in a popup opened from
/// inside one. A recipe reads it to draw a control without a box of its own
/// inside the group's frame.
pub fn use_input_group_state() -> Option<Value<InputGroupState>> {
    input_group().map(|group| group.state)
}

fn input_group() -> Option<InputGroupContext> {
    match control_scope() {
        ControlScope::InputGroup(group) => Some(group),
        _ => None,
    }
}
