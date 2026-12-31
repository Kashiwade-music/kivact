//! Role: What the authors of a control say of it, for the node that is the control.
//!
//! A field and a caller mark the root of a component. In most components with
//! an editor the root is a box around it, so the component hands these facts on.

use crate::helpers::report_unnamed;
use kivact_core::custom::Caller;
use kivact_core::state::{IntoValue, Value};
use kivact_core::view::{Element, NodeRef};
use std::panic::Location;

/// The name, the relations and the flags of one control.
#[derive(Clone, Default)]
pub(crate) struct ControlSemantics {
    pub(crate) name: Option<Value<String>>,
    pub(crate) labelled_by: Vec<NodeRef>,
    pub(crate) described_by: Vec<NodeRef>,
    pub(crate) required: Option<Value<bool>>,
    pub(crate) invalid: Option<Value<bool>>,
    pub(crate) disabled: Option<Value<bool>>,
}

impl ControlSemantics {
    /// What `caller` says, with the component's `label` as the name of a
    /// control that the caller gives none.
    pub(crate) fn of(caller: &Caller, label: Option<Value<String>>) -> Self {
        Self {
            name: caller.name().or(label),
            labelled_by: caller.labelled_by().to_vec(),
            described_by: caller.described_by().to_vec(),
            required: caller.required(),
            invalid: caller.invalid(),
            disabled: caller.disabled(),
        }
    }

    pub(crate) fn is_named(&self) -> bool {
        self.name.is_some() || !self.labelled_by.is_empty()
    }

    /// Report the control `what` created at `at` if nothing names it.
    pub(crate) fn named(mut self, what: &str, at: &Location<'_>) -> Self {
        if !self.is_named() {
            report_unnamed(what, at);
            // The parts inside do not report it again.
            self.name = Some(String::new().into_value());
        }
        self
    }

    /// The same marks for one of several editors of a component, called `name`.
    pub(crate) fn of_part(&self, name: Value<String>) -> Self {
        Self {
            name: Some(name),
            labelled_by: Vec::new(),
            ..self.clone()
        }
    }

    /// The name as text, empty when only other nodes name the control.
    pub(crate) fn text(&self) -> Value<String> {
        self.name.unwrap_or_else(|| String::new().into_value())
    }

    pub(crate) fn is_invalid(&self) -> Value<bool> {
        self.invalid.unwrap_or_else(|| false.into_value())
    }

    pub(crate) fn is_disabled(&self) -> Value<bool> {
        self.disabled.unwrap_or_else(|| false.into_value())
    }

    /// Mark `control` with these facts.
    pub(crate) fn give_to<C: Element>(&self, control: C) -> C {
        let mut control = control;
        if let Some(name) = self.name {
            control = control.name(name);
        }
        if let Some(invalid) = self.invalid {
            control = control.invalid(invalid);
        }
        if let Some(disabled) = self.disabled {
            control = control.disabled(disabled);
        }
        control.with_node(|mut node| {
            for label in &self.labelled_by {
                node = node.labelled_by(*label);
            }
            for description in &self.described_by {
                node = node.described_by(*description);
            }
            match self.required {
                Some(required) => node.required(required),
                None => node,
            }
        })
    }
}

/// Whether either flag is on; `None` when neither is given.
pub(crate) fn either(
    first: Option<Value<bool>>,
    second: Option<Value<bool>>,
) -> Option<Value<bool>> {
    match (first, second) {
        (Some(first), Some(second)) => Some((move || first.get() || second.get()).into_value()),
        (first, second) => first.or(second),
    }
}
