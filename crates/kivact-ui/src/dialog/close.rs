//! Role: The button that closes the dialog it stands in.

use crate::button::{Button, ButtonVariant, button};
use crate::dialog::surface::Enclosing;
use kivact_core::ErrorKind;
use kivact_core::custom::raise;
use kivact_core::state::{IntoText, try_use_context};
use kivact_core::view::Element;

/// A button that closes the dialog, sheet, drawer or popover around it.
///
/// It finds the dialog by context, so the content needs no signal to close
/// it. It is a [`button`](crate::button()) with the `Outline` variant and
/// takes all of its options. An `on_press` of its own runs before the dialog
/// closes, and one that returns an error keeps the dialog open. Outside a
/// [`dialog`](crate::dialog()) there is nothing to close, and building it panics.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::dialog_close;
///
/// fn delete_dialog(open: Signal<bool>) -> impl IntoView {
///     dialog("Delete the file?", open)
///         .content(|| text("This cannot be undone."))
///         .footer(|| {
///             (
///                 dialog_close("Cancel"),
///                 dialog_close("Delete")
///                     .variant(ButtonVariant::Danger)
///                     .on_press(|| println!("deleted")),
///             )
///         })
/// }
/// ```
#[track_caller]
pub fn dialog_close(label: impl IntoText) -> Button {
    let Some(Enclosing(dialog)) = try_use_context::<Enclosing>() else {
        raise(
            ErrorKind::Message,
            "dialog_close: no dialog around it; build it in the content or the footer of a dialog",
        )
    };
    button(label)
        .variant(ButtonVariant::Outline)
        .with_node(|node| node.part(dialog.close_trigger()))
}
