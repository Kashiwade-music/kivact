//! Role: What an input group tells the controls inside it: its state and its semantics.

use crate::control_semantics::ControlSemantics;
use crate::input_group::look::InputGroupState;
use crate::presence::Presence;
use kivact_core::state::Value;
use std::rc::Rc;

#[derive(Clone)]
pub(crate) struct InputGroupContext {
    pub(crate) state: Value<InputGroupState>,
    /// The group's name, its field's hint and error, and its flags.
    pub(crate) semantics: Rc<ControlSemantics>,
    /// The adornment around the place that asks; `None` among the controls.
    pub(crate) adornment: Option<Adornment>,
}

impl InputGroupContext {
    /// What the group says of a control at the place that asks. The hint, the
    /// error and the flags are about the group's value, which the controls
    /// edit; a control in an adornment takes only the name.
    pub(crate) fn semantics(&self) -> ControlSemantics {
        match self.adornment {
            None => ControlSemantics::clone(&self.semantics),
            Some(_) => ControlSemantics {
                name: self.semantics.name,
                ..ControlSemantics::default()
            },
        }
    }
}

/// What an adornment holds, which decides its distance to the group's edge.
#[derive(Clone, Copy)]
pub(crate) struct Adornment {
    pub(crate) buttons: Presence,
    pub(crate) kbds: Presence,
}
