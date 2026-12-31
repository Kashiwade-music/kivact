//! Role: The small icon button in a sidebar's rows, and the menu a control opens.

use super::look::{SidebarTheme, themed};
use super::pressable::pressable;
use super::state::SidebarActionState;
use crate::{Menu, Tooltip};
use kivact_core::state::{Callback, ItemKey, Signal, Value, callback, memo, try_use_context};
use kivact_core::view::{Node, Role, View, node};
use kivact_macros::component;

/// A control before the menu it opens is attached to it.
pub(super) enum Trigger {
    /// As it is.
    Plain(Node),
    /// With a tooltip.
    Hinted(Tooltip<Node>),
}

/// The menu a sidebar's control opens. Any [`menu`](crate::menu) converts to it.
pub struct SidebarPopup {
    open: Signal<bool>,
    attach: Box<dyn FnOnce(Trigger) -> View>,
}

impl<K: ItemKey> From<Menu<K>> for SidebarPopup {
    fn from(menu: Menu<K>) -> Self {
        let (menu, open) = menu.with_open_state();
        Self {
            open,
            attach: Box::new(move |trigger| match trigger {
                Trigger::Plain(node) => menu.attach(node),
                Trigger::Hinted(tooltip) => menu.attach(tooltip),
            }),
        }
    }
}

impl SidebarPopup {
    /// Whether the menu is open.
    pub(super) fn is_open(&self) -> Signal<bool> {
        self.open
    }

    /// `trigger` with the menu it opens.
    pub(super) fn attach(self, trigger: Trigger) -> View {
        (self.attach)(trigger)
    }
}

/// Whether the actions of the menu row around wait until it is hovered.
#[derive(Clone, Copy)]
pub(super) struct OnHoverCx(pub(super) Value<bool>);

/// A small icon button named `label`, for the `action` of a
/// [`sidebar_group`](super::sidebar_group) or of a
/// [`sidebar_menu_button`](super::sidebar_menu_button).
///
/// `menu` makes it open a menu:
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::{sidebar_action, sidebar_menu_button};
/// use kivact::view::Placement;
///
/// fn project() -> impl IntoView {
///     let entries = vec![MenuEntry::item("share", "Share"), MenuEntry::item("delete", "Delete")];
///     sidebar_menu_button("Travel").action(
///         sidebar_action("More")
///             .icon(icon("ellipsis"))
///             .menu(menu("More", entries).placement(Placement::End)),
///     )
/// }
/// ```
#[component]
pub fn sidebar_action(
    label: Value<String>,
    icon: Option<View>,
    on_press: Option<Callback<()>>,
    menu: Option<SidebarPopup>,
    expanded: Option<Value<bool>>,
) -> impl Element {
    let on_hover = try_use_context::<OnHoverCx>();
    let opened = menu.as_ref().map(SidebarPopup::is_open);
    let state = memo(move || SidebarActionState {
        on_hover: on_hover.is_some_and(|cx| cx.0.get()),
        expanded: expanded.is_some_and(|expanded| expanded.get())
            || opened.is_some_and(|open| open.get()),
    });
    let press = on_press.unwrap_or_else(|| callback(|()| {}));
    let button = pressable(node().name(label), Role::Button, press);
    let button = match expanded {
        Some(expanded) => button.expanded(expanded),
        None => button,
    };
    let button = themed(button, |r: &SidebarTheme| r.action_recipe(), state).child(icon);
    node().child(match menu {
        Some(menu) => menu.attach(Trigger::Plain(button)),
        None => button.into_view(),
    })
}
