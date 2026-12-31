//! Role: Render themed menus recursively over shared menu level parts.
//!
//! `view` has the component and its triggers: the theme's button, the
//! caller's (`.attach`), a right-click target (`.attach_context`) and a menu
//! bar's title. `level` draws one level of the open menu with its rows and,
//! through them, its submenus. The state of every part says whether the menu
//! is a dropdown, a context menu or a menu bar's, so one table has the looks
//! of all three.

mod level;
pub(crate) mod look;
pub(crate) mod view;

pub use view::{Menu, menu};
