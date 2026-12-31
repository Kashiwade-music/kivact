//! Role: Children a component makes into views itself, inside the contexts it provides.

use super::{IntoView, View};

/// Children made into views when the component asks: a component that
/// provides a context to its children calls [`Children::into_views`]
/// inside that context.
///
/// Any view converts to it: one view, or a tuple, an array or a `Vec` of views, whose
/// members are then the children.
pub struct Children(Box<dyn FnOnce() -> View>);

impl Children {
    /// Make the children into views now, one for each child.
    pub fn into_views(self) -> Vec<View> {
        (self.0)().into_children()
    }
}

impl<V: IntoView> From<V> for Children {
    fn from(children: V) -> Self {
        Self(Box::new(move || children.into_view()))
    }
}
