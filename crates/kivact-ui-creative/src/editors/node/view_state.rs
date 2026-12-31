//! Role: Application-owned bindings for this component view state.
use crate::editors::node::model::NodeSelection;
use kivact::interaction::ZoomPan;
use kivact::state::Signal;
use kivact::state::signal;
/// The view state of a [`node_editor`](crate::editors::node).
#[derive(Clone, Copy)]
pub struct NodeState {
    /// The selected nodes or the selected link.
    pub selection: Signal<NodeSelection>,
    /// The canvas's pan and zoom.
    pub transform: Signal<ZoomPan>,
}

impl NodeState {
    /// Nothing selected and the identity transform. Setup only.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            selection: signal(NodeSelection::default()),
            transform: signal(ZoomPan::default()),
        }
    }
}

impl Default for NodeState {
    /// Same as [`NodeState::new`]. Setup only.
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}
