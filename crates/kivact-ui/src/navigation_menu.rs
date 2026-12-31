//! Role: The navigation menu: entries over one open panel, and the links in a panel.

pub(crate) mod context;
pub(crate) mod link;
pub(crate) mod look;
mod view;

pub use view::{NavigationItem, NavigationMenu, navigation_menu};
