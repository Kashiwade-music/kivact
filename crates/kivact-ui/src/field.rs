//! Role: Wire a visible label, hint and error to the control of a form field.
//!
//! A field holds the label, the control it is given, an optional hint and an
//! optional error message, stacked or side by side. The wiring is the
//! field's: the label is the control's accessible name (`labelled_by`, and
//! the name itself), the hint and the error describe it (`described_by`), and
//! the field's error, invalid and disabled states reach the control and the
//! label together. The error message and its relation exist only while the
//! error is `Some`. Pressing the label activates the control through the
//! shared activation authority.
pub(crate) mod look;
mod parts;
mod view;

pub use look::{ControlSide, FieldOrientation, FieldVariant};
pub use view::{Field, field};
