//! Role: The press, hover and focus tracking the parts of the sidebar share.

use kivact_core::custom::part;
use kivact_core::state::Callback;
use kivact_core::view::{Element, Node, Role};

/// `root` as a focusable `role` that reports its activation (click, Enter,
/// Space, assistive technology) to `on_press`.
pub(super) fn pressable(root: Node, role: Role, on_press: Callback<()>) -> Node {
    root.with_node(|root| root.part(part(|input| input)).role(role))
        .focusable(true)
        .on_press(on_press)
}
