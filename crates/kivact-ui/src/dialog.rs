//! Role: Render themed dialog frames while shared parts own their lifetime.
//!
//! The builder is itself the view: the body comes from `.content(factory)`
//! and the actions row from `.footer(factory)`, and one renderer draws every
//! [`DialogKind`] from `use_dialog`'s or `use_popup`'s parts with
//! [`DialogState`](look::DialogState). The header is the optional media view,
//! the title and the description; a hidden title leaves the heading out, and
//! a header with nothing left to show is left out. The body scrolls when the
//! panel does not fit the window, under a header and over a footer that stay;
//! a popover's does not. The close button is the panel's last child (its
//! recipe places it, usually at the top right), so the initial focus goes to
//! the content's first control and the close button is the last tab stop.
//!
//! A dialog that is modal covers the page with one scrim; a dialog opened
//! from inside it adds none. The caller's modifiers (`.style`, `.test_id`,
//! `.variant`) go to the surface, which is built again on every opening from
//! a copy of them. Entering and leaving are the `enter` and `exit` styles the
//! surface recipe returns; where the panel stands, and a drawer's motion
//! (`drawer`), are the dialog's. The content finds the dialog around it by
//! context, so [`dialog_close`] needs no signal.
mod close;
mod drawer;
pub(crate) mod look;
mod settings;
mod surface;
mod view;

pub use close::dialog_close;
pub use look::DialogKind;
pub use view::{Dialog, dialog};
