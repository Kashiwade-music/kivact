//! Role: The sidebar: its provider, panel, rail, trigger, groups and menus.
//! With their recipes and theme variables.
//!
//! The provider lays the sidebar beside the page, or in a sheet over it in a
//! narrow window, and shares its open state with everything below it. The
//! panel (`sidebar()`) tells the parts inside it how much of them shows.

pub(crate) mod look;
pub mod vars;

mod action;
mod group;
mod menu;
mod menu_button;
mod panel;
mod pressable;
mod provider;
mod recipes;
mod recipes_menu;
mod resize;
mod state;
mod trigger;

pub use action::{SidebarAction, SidebarPopup, sidebar_action};
pub use group::{SidebarGroup, sidebar_group};
pub use menu::{
    SidebarInput, SidebarMenu, SidebarMenuSkeleton, SidebarMenuSubButton, SidebarSeparator,
    sidebar_input, sidebar_menu, sidebar_menu_skeleton, sidebar_menu_sub_button, sidebar_separator,
};
pub use menu_button::{SidebarMenuButton, sidebar_menu_button};
pub use panel::{Sidebar, sidebar};
pub use provider::{SidebarProvider, sidebar_provider};
pub use state::{
    SidebarChevron, SidebarCollapsible, SidebarHandle, SidebarMenuButtonVariant, SidebarResize,
    SidebarSide, SidebarVariant, use_sidebar,
};
pub use trigger::{SidebarTrigger, sidebar_trigger};
