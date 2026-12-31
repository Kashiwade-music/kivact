//! Role: The menu component: its trigger, its context target and its top level.

use crate::button_group::joined;
use crate::button_group::look::ButtonGroupMemberKind;
use crate::control_scope::control_disabled;
use crate::control_size::{ControlSize, default_control_size};
use crate::helpers::open_while_enabled;
use crate::layer::with_base_recipe_style;
use crate::menu::level::{Level, surface};
use crate::menu::look::{MenuKind, MenuTheme, MenuTriggerState};
use kivact_core::custom::{Caller, Part};
use kivact_core::state::{Callback, IntoValue, ItemKey, Signal, Value, signal};
use kivact_core::style::use_theme;
use kivact_core::view::{
    Element, IntoView, Node, NodeRef, SurfacePlacement, Variants, View, ViewFn, node, node_ref,
    text, with_popup,
};
use kivact_interaction::{ListItemState, MenuApi, MenuEntry, MenuItemState};
use kivact_macros::component;
use std::rc::Rc;

/// A button named `label` that opens a menu of `items`; `on_activate` gets
/// the key of the chosen one.
///
/// [`attach`](Menu::attach) opens the menu from a trigger of your own,
/// [`attach_context`](Menu::attach_context) by a right click on a target, and
/// a [`menubar`](crate::menubar) takes menus as they are.
///
/// An item row shows its check or radio mark, its icon, its label over its
/// description, its shortcut and a submenu's chevron. An
/// [`inset`](MenuEntry::inset) row lines up with rows that have a mark.
/// `item` replaces what an item row shows, in every level: it is built once
/// per row from the entry and its state; the row, its keys and its look stay.
///
/// The modifiers of the menu (`.style(..)`, `.disabled(..)`) are its
/// trigger's.
///
/// - `size` is the size of the button, by default that of the group around it.
/// - `open` is the menu's open state, to open or watch it from outside.
/// - `placement` is where the menu opens, `Placement::Below` or
///   `Placement::End.align(OverlayAlign::End).offset(8.0)`: a side of the
///   trigger, or of the pointer for a context menu. What it leaves open is
///   the theme's. Submenus open beside their item.
/// - `width` fixes the width of the menu in logical px. Without it the menu
///   is as wide as its content, at least the theme's least width and, under
///   a trigger, by default the trigger's.
///
/// ```no_run
/// use kivact::prelude::*;
///
/// fn actions() -> impl IntoView {
///     let entries = vec![MenuEntry::item("new", "New"), MenuEntry::item("open", "Open")];
///     menu("File", entries).on_activate(|key: &'static str| println!("{key}"))
/// }
/// ```
#[component]
pub fn menu<K: ItemKey>(
    label: Value<String>,
    items: Value<Vec<MenuEntry<K>>>,
    on_activate: Option<Callback<K>>,
    size: Option<Value<ControlSize>>,
    open: Option<Signal<bool>>,
    placement: Option<SurfacePlacement>,
    width: Option<Value<f64>>,
    item: Option<Rc<dyn Fn(Value<MenuEntry<K>>, Value<MenuItemState>) -> View>>,
    #[caller] caller: Caller,
) -> impl Element {
    let disabled = control_disabled(&caller);
    let open = open.unwrap_or_else(|| signal(false));
    let session = Session {
        items,
        on_activate,
        size,
        open: Some(open_while_enabled(open, disabled)),
        placement,
        width,
        item,
        variants: caller.variants(),
    };
    let root = match disabled {
        Some(disabled) => node().disabled(disabled),
        None => node(),
    };
    let behavior = session.behavior();
    let (trigger, level) =
        session.trigger_and_level(behavior, root.name(label), label, MenuKind::Dropdown);
    let trigger = joined(trigger, &caller.variants(), ButtonGroupMemberKind::Plain);
    with_popup(trigger, level)
}

impl<K: ItemKey> Menu<K> {
    /// Opens the menu from `trigger` (a press, Enter, Space or the Down key)
    /// and returns the trigger with the menu. The trigger keeps its own name
    /// and role; one without a role is a `Role::Button`. The menu is named by
    /// the trigger, and labelled by it where the trigger has no name of its own.
    pub fn attach<T: Element + IntoView>(self, trigger: T) -> View {
        self.attached(trigger, Opening::Trigger)
    }

    /// Opens the menu by a right click or the context-menu key on `target`,
    /// at the pointer, and returns the target with the menu. The menu is named
    /// by the target, or by its own `label` where the target has no name.
    pub fn attach_context<T: Element + IntoView>(self, target: T) -> View {
        self.attached(target, Opening::Context)
    }

    /// [`attach_context`](Self::attach_context) for the right clicks that
    /// nothing inside `target` takes.
    pub(crate) fn attach_context_fallback<T: Element + IntoView>(self, target: T) -> View {
        self.attached(target, Opening::ContextFallback)
    }

    fn attached<T: Element + IntoView>(self, trigger: T, opening: Opening) -> View {
        let (label, root, session) = self.session();
        let kind = match opening {
            Opening::Trigger => MenuKind::Dropdown,
            Opening::Context | Opening::ContextFallback => MenuKind::Context,
        };
        let behavior = session.behavior();
        let part = match opening {
            Opening::Trigger => behavior.trigger(),
            Opening::Context => behavior.context_trigger(),
            Opening::ContextFallback => behavior.context_fallback_trigger(),
        };
        let anchor = node_ref();
        let mut trigger = trigger.node_ref(anchor);
        let name = trigger.node_mut().authored().name();
        let name = match kind {
            MenuKind::Context => name.or(Some(label)),
            MenuKind::Dropdown | MenuKind::Menubar => name,
        };
        let role = trigger.node_mut().accessible_role();
        let trigger = trigger.with_node(|node| {
            let node = node.part(part);
            let node = match role {
                Some(role) => node.role(role),
                None => node,
            };
            node.absorb(root)
        });
        (trigger, session.top_level(behavior, anchor, name, kind)).into_view()
    }

    /// The menu's title, the caller's modifiers and the rest of the props.
    fn session(self) -> (Value<String>, Node, Session<K>) {
        let variants = self.__root.authored().variants();
        (
            IntoValue::into_value(self.label),
            self.__root,
            Session {
                items: IntoValue::into_value(self.items),
                on_activate: self.on_activate.map(Callback::from_handler),
                size: self.size.map(IntoValue::into_value),
                open: self.open,
                placement: self.placement,
                width: self.width.map(IntoValue::into_value),
                item: self.item,
                variants,
            },
        )
    }

    /// The menu with the signal it opens with: the caller's, or one made now.
    pub(crate) fn with_open_state(self) -> (Self, Signal<bool>) {
        let open = self.open.unwrap_or_else(|| signal(false));
        (self.open(open), open)
    }

    /// The menu as one of a menu bar's: its title, its behavior and what is
    /// needed to draw it.
    pub(crate) fn into_bar(self) -> BarMenu<K> {
        let (label, root, session) = self.session();
        BarMenu {
            behavior: session.behavior(),
            label,
            root,
            session,
        }
    }
}

/// One menu of a menu bar, before it is drawn.
pub(crate) struct BarMenu<K: ItemKey> {
    pub(crate) behavior: MenuApi<K>,
    pub(crate) label: Value<String>,
    root: Node,
    session: Session<K>,
}

impl<K: ItemKey> BarMenu<K> {
    /// The menu's trigger in the bar, with the bar's `item` part, and its
    /// top level.
    pub(crate) fn into_view(mut self, item: Part<ListItemState>) -> View {
        let root = match self.root.accessible_disabled() {
            Some(disabled) => node().disabled(disabled),
            None => node(),
        };
        let (trigger, level) = self.session.trigger_and_level(
            self.behavior,
            root.name(self.label),
            self.label,
            MenuKind::Menubar,
        );
        (trigger.part(item).absorb(self.root), level).into_view()
    }
}

/// How the top level of an attached menu is opened.
#[derive(Clone, Copy, PartialEq)]
enum Opening {
    Trigger,
    Context,
    ContextFallback,
}

/// What a row shows, from its entry and its state.
type ItemSlot<K> = Rc<dyn Fn(Value<MenuEntry<K>>, Value<MenuItemState>) -> View>;

/// What a menu is built from, besides its title.
struct Session<K: ItemKey> {
    items: Value<Vec<MenuEntry<K>>>,
    on_activate: Option<Callback<K>>,
    size: Option<Value<ControlSize>>,
    open: Option<Signal<bool>>,
    placement: Option<SurfacePlacement>,
    width: Option<Value<f64>>,
    item: Option<ItemSlot<K>>,
    variants: Variants,
}

impl<K: ItemKey> Session<K> {
    fn behavior(&self) -> MenuApi<K> {
        let open = self.open.unwrap_or_else(|| signal(false));
        let behavior = kivact_interaction::use_menu(self.items, open);
        match self.on_activate {
            Some(choose) => behavior.on_activate(move |key| choose.call(key)),
            None => behavior,
        }
    }

    /// The theme's own trigger, titled `label`, and the top level under it.
    fn trigger_and_level(
        self,
        behavior: MenuApi<K>,
        root: Node,
        label: Value<String>,
        kind: MenuKind,
    ) -> (Node, View) {
        let part = behavior.trigger();
        let state = part.state();
        let anchor = node_ref();
        let size = self.size.unwrap_or_else(default_control_size);
        let trigger = with_base_recipe_style(
            root.node_ref(anchor),
            |r: &MenuTheme| r.trigger_recipe(),
            &self.variants,
            move || {
                let state = state.get();
                MenuTriggerState {
                    input: state.input,
                    open: state.open,
                    kind,
                    size: size.get(),
                }
            },
        )
        .part(part)
        .child(text(label));
        (trigger, self.top_level(behavior, anchor, Some(label), kind))
    }

    /// Where the top level opens: the caller's placement over the theme's.
    fn placement(&self, kind: MenuKind) -> SurfacePlacement {
        let theme = use_theme().get().ext::<MenuTheme>().layout_value().of(kind);
        crate::helpers::placement_over(self.placement, theme.top)
    }

    fn top_level(
        self,
        behavior: MenuApi<K>,
        anchor: NodeRef,
        name: Option<Value<String>>,
        kind: MenuKind,
    ) -> View {
        let layout = use_theme().get().ext::<MenuTheme>().layout_value().of(kind);
        let placement = self.placement(kind);
        let slot = self.item.map(|content| {
            ViewFn::from(
                move |(entry, state): (Value<MenuEntry<K>>, Value<MenuItemState>)| {
                    content(entry, state)
                },
            )
        });
        surface(
            Level {
                behavior,
                anchor,
                placement,
                fits_anchor: layout.fits_anchor && kind != MenuKind::Context,
                kind,
                is_submenu: false,
                width: self.width,
                name,
                variants: self.variants,
            },
            slot,
        )
    }
}
