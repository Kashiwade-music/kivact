//! Role: The icon in the media box of the Lyra alert dialog.

use kivact::state::IntoValue;
use kivact::style::{Icon, style};
use kivact::view::{Node, icon};

/// The icon for the `.media(..)` of an alert dialog (alert-dialog.tsx
/// `AlertDialogMedia`): 24 px in the 40 px box that the dialog draws.
///
/// The box is muted; `.variant(..)` on the dialog gives it another
/// [`AlertDialogMediaVariant`](crate::AlertDialogMediaVariant).
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::DialogKind;
/// use kivact_ui_basic as basic;
///
/// fn delete(open: Signal<bool>) -> impl IntoView {
///     dialog("Delete chat?", open)
///         .kind(DialogKind::AlertModal)
///         .variant(basic::AlertDialogMediaVariant::Destructive)
///         .media(|| basic::alert_dialog_media("trash-2"))
/// }
/// ```
#[track_caller]
pub fn alert_dialog_media(glyph: impl IntoValue<Icon>) -> Node {
    icon(glyph).style(style().size(24, 24))
}
