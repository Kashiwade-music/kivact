//! Role: A control with the views that float beside it.

use crate::view::descriptor::{IntoView, View};
use crate::view::element_data::{Element, Node};

/// A control and its popups. Built by [`with_popup`].
pub struct WithPopup {
    control: Node,
    popup: View,
}

/// `control` with `popup` mounted after it as its sibling: what a component
/// returns whose root opens an [`overlay`](crate::view::overlay), such as a
/// select's trigger.
///
/// The modifiers of the caller go to the control. The popup is no child of
/// it, so its content neither names the control nor sends it its events.
///
/// ```
/// # use kivact_core as kivact;
/// use kivact::state::Signal;
/// use kivact::view::{Element, Placement, node, node_ref, overlay, show, text, with_popup};
/// fn info(open: Signal<bool>) -> impl Element {
///     let anchor = node_ref();
///     with_popup(
///         node().node_ref(anchor).on_press(move || open.set(true)).child(text("Info")),
///         show(open, move || overlay(anchor, Placement::Below, text("More"))),
///     )
/// }
/// ```
pub fn with_popup(control: Node, popup: impl IntoView) -> WithPopup {
    WithPopup {
        control,
        popup: popup.into_view(),
    }
}

impl Element for WithPopup {
    fn node_mut(&mut self) -> &mut Node {
        &mut self.control
    }
}

impl IntoView for WithPopup {
    fn into_view(self) -> View {
        (self.control, self.popup).into_view()
    }
}
