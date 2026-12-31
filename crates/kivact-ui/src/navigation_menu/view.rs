//! Role: The navigation menu component, its triggers, links and panels.

use crate::control_scope::outside_groups;
use crate::navigation_menu::link::current_page;
use crate::navigation_menu::look::{
    NavigationActionState, NavigationMenuTheme, NavigationPanelState, NavigationTriggerState,
};
use kivact_core::custom::Caller;
use kivact_core::state::{
    Callback, IntoHandler, IntoText, IntoValue, Signal, Value, memo, on_cleanup, signal,
};
use kivact_core::style::use_theme;
use kivact_core::view::{
    CurrentItem, Element, Handled, IntoView, IntoViewFn, Key, NodeRef, Orientation, PointerPhase,
    Role, SurfacePlacement, Variants, View, ViewFn, icon, node, node_ref, overlay, show,
};
use kivact_interaction::{NavigationMenuApi, NavigationPanelApi, use_navigation_menu};
use kivact_macros::component;
use std::time::Duration;

/// One entry of a [`navigation_menu`]: a trigger with a panel, or a link.
pub struct NavigationItem {
    label: Value<String>,
    action: ItemAction,
    current: Option<Value<bool>>,
    disabled: Option<Value<bool>>,
}

/// What an entry does.
enum ItemAction {
    /// Opens a panel with this content.
    Panel(ViewFn),
    /// Runs this.
    Link(Callback<()>),
}

impl NavigationItem {
    /// An entry that opens a panel. `content` builds the panel's content each
    /// time it opens.
    #[track_caller]
    pub fn panel<V: IntoView>(label: impl IntoText, content: impl IntoViewFn<V>) -> Self {
        Self {
            label: label.into_text_value(),
            action: ItemAction::Panel(content.into_view_fn()),
            current: None,
            disabled: None,
        }
    }

    /// An entry without a panel: choosing it runs `on_press` and closes an
    /// open panel.
    #[track_caller]
    pub fn link<M>(label: impl IntoText, on_press: impl IntoHandler<(), M>) -> Self {
        Self {
            label: label.into_text_value(),
            action: ItemAction::Link(Callback::from_handler(on_press.into_handler())),
            current: None,
            disabled: None,
        }
    }

    /// Mark the entry, while true: a link as the one of the page the user is
    /// on, an entry with a panel as the one that page is found under.
    #[track_caller]
    pub fn current(mut self, current: impl IntoValue<bool>) -> Self {
        self.current = Some(current.into_value());
        self
    }

    /// Take no press and open no panel, while true. `.disabled(..)` on the
    /// menu disables every entry.
    #[track_caller]
    pub fn disabled(mut self, disabled: impl IntoValue<bool>) -> Self {
        self.disabled = Some(disabled.into_value());
        self
    }
}

/// A row of navigation entries, of which at most one shows its panel.
///
/// `label` names the navigation for assistive technology. The pointer opens a
/// panel by resting on its trigger and closes it by leaving; a press, Enter,
/// Space or the Down key keeps it open. Escape closes it. The arrow keys move
/// along the row. Links in a panel are
/// [`navigation_menu_link`](crate::navigation_menu_link)s, which close it.
///
/// `open` is whether any panel shows. `open_delay` (none) is how long the
/// pointer rests before a panel opens, and `close_delay` (150 ms) how long a
/// panel stays after it leaves. `placement` is where a panel opens; what it
/// leaves out comes from the theme. `indicator` draws a mark under the
/// trigger of the open panel (default false).
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::{NavigationItem, navigation_menu, navigation_menu_link};
///
/// fn site() -> impl IntoView {
///     navigation_menu(
///         "Site",
///         [
///             NavigationItem::panel("Guides", || {
///                 navigation_menu_link("Install").on_press(|| println!("install"))
///             }),
///             NavigationItem::link("About", || println!("about")),
///         ],
///     )
/// }
/// ```
#[component]
pub fn navigation_menu(
    label: Value<String>,
    items: Vec<NavigationItem>,
    open: Option<Signal<bool>>,
    #[prop(default = Duration::ZERO)] open_delay: Duration,
    #[prop(default = Duration::from_millis(150))] close_delay: Duration,
    placement: Option<SurfacePlacement>,
    #[prop(default = false)] indicator: bool,
    #[caller] caller: Caller,
) -> impl Element {
    let variants = caller.variants();
    let disabled = caller.disabled().unwrap_or_else(|| false.into_value());
    let api = use_navigation_menu(open.unwrap_or_else(|| signal(false)));
    let state = api.state();
    let own = *use_theme()
        .get()
        .ext::<NavigationMenuTheme>()
        .placement_value();
    let shared = Shared {
        disabled,
        variants: variants.clone(),
        placement: crate::helpers::placement_over(placement, own),
        open_delay,
        close_delay,
        indicator,
    };
    let entries: Vec<View> = items
        .into_iter()
        .map(|item| match item.action {
            ItemAction::Panel(content) => {
                let panel = api.panel();
                on_cleanup(move || panel.removed());
                let anchor = node_ref();
                let entry = Entry::new(item.label, item.current, item.disabled, &shared);
                (
                    navigation_trigger(panel, entry, anchor, &shared),
                    navigation_panel(api, panel, item.label, content, anchor, shared.clone()),
                )
                    .into_view()
            }
            ItemAction::Link(press) => {
                let entry = Entry::new(item.label, item.current, item.disabled, &shared);
                navigation_link(api, entry, press, &shared)
            }
        })
        .collect();
    crate::layer::with_base_recipe_style(
        node()
            .role(Role::Navigation)
            .name(label)
            .roving_focus(Orientation::Horizontal),
        |r: &NavigationMenuTheme| r.root_recipe(),
        &variants,
        move || state.get(),
    )
    .child(entries)
}

/// What every entry of a menu is built with.
#[derive(Clone)]
struct Shared {
    disabled: Value<bool>,
    variants: Variants,
    placement: SurfacePlacement,
    open_delay: Duration,
    close_delay: Duration,
    indicator: bool,
}

/// What the button of an entry is told.
#[derive(Clone, Copy)]
struct Entry {
    label: Value<String>,
    current: Value<bool>,
    disabled: Value<bool>,
}

impl Entry {
    fn new(
        label: Value<String>,
        current: Option<Value<bool>>,
        own: Option<Value<bool>>,
        shared: &Shared,
    ) -> Self {
        let menu = shared.disabled;
        Self {
            label,
            current: current.unwrap_or_else(|| false.into_value()),
            disabled: match own {
                Some(own) => memo(move || menu.get() || own.get()),
                None => menu,
            },
        }
    }
}

/// The panel of an entry, mounted while it is open.
fn navigation_panel(
    api: NavigationMenuApi,
    panel: NavigationPanelApi,
    label: Value<String>,
    content: ViewFn,
    anchor: NodeRef,
    shared: Shared,
) -> View {
    let entry = api.entry();
    let state = move || NavigationPanelState { entry: entry.get() };
    let Shared {
        variants,
        placement,
        close_delay,
        ..
    } = shared;
    show(panel.is_open(), move || {
        let content = content.clone();
        let panel_view = crate::layer::with_recipe_style(
            node().role(Role::Group).name(label),
            |r: &NavigationMenuTheme| r.panel_recipe(),
            &variants,
            state,
        )
        .child(
            crate::layer::with_recipe_style(
                node(),
                |r: &NavigationMenuTheme| r.content_recipe(),
                &variants,
                state,
            )
            .child(crate::navigation_menu::context::provide_panel(
                kivact_core::state::callback(move |()| panel.hide()),
                variants.clone(),
                move || outside_groups(&content),
            )),
        );
        overlay(anchor, placement.side, panel_view)
            .placed(placement)
            .with_node(|n| n.part(panel.content()))
            .on_pointer(move |event| {
                match event.phase() {
                    PointerPhase::Enter => panel.hover_after(Duration::ZERO),
                    PointerPhase::Leave => panel.leave_after(close_delay),
                    _ => (),
                }
                Handled::No
            })
            .on_key(move |event| {
                if event.key() == Key::Escape {
                    panel.hide();
                    anchor.focus();
                    Handled::Yes
                } else {
                    Handled::No
                }
            })
    })
    .into_view()
}

/// The trigger of a panel.
fn navigation_trigger(
    panel: NavigationPanelApi,
    entry: Entry,
    anchor: NodeRef,
    shared: &Shared,
) -> View {
    let shown = panel.is_open();
    let (current, disabled) = (entry.current, entry.disabled);
    let (open_delay, close_delay) = (shared.open_delay, shared.close_delay);
    let state = move || NavigationTriggerState {
        open: shown.get(),
        current: current.get(),
    };
    let chevron = crate::layer::with_recipe_style(
        icon("chevron-down"),
        |r: &NavigationMenuTheme| r.chevron_recipe(),
        &shared.variants,
        state,
    );
    let variants = shared.variants.clone();
    let indicator = shared.indicator.then(|| {
        show(shown, move || {
            crate::layer::with_recipe_style(
                node().hit_testable(false),
                |r: &NavigationMenuTheme| r.indicator_recipe(),
                &variants,
                state,
            )
        })
    });
    crate::layer::with_recipe_style(
        crate::button(entry.label)
            .disabled(disabled)
            .children((chevron, indicator))
            .with_node(|n| {
                n.part(panel.trigger())
                    .current_item(memo(move || current.get().then_some(CurrentItem::True)))
            })
            .node_ref(anchor)
            .on_pointer(move |event| {
                match event.phase() {
                    PointerPhase::Enter if !disabled.get_untracked() => {
                        panel.hover_after(open_delay)
                    }
                    PointerPhase::Leave => panel.leave_after(close_delay),
                    _ => (),
                }
                Handled::No
            })
            .on_key(move |event| match event.key() {
                Key::Escape if shown.get_untracked() => {
                    panel.hide();
                    Handled::Yes
                }
                Key::ArrowDown if !disabled.get_untracked() => {
                    panel.show();
                    Handled::Yes
                }
                _ => Handled::No,
            }),
        |r: &NavigationMenuTheme| r.trigger_recipe(),
        &shared.variants,
        state,
    )
    .into_view()
}

/// An entry without a panel.
fn navigation_link(
    api: NavigationMenuApi,
    entry: Entry,
    press: Callback<()>,
    shared: &Shared,
) -> View {
    let current = entry.current;
    crate::layer::with_recipe_style(
        crate::button(entry.label)
            .disabled(entry.disabled)
            .with_node(|node| node.role(Role::Link).current_item(current_page(current)))
            .on_press(move || {
                api.hide();
                press.call(());
            }),
        |r: &NavigationMenuTheme| r.action_recipe(),
        &shared.variants,
        move || NavigationActionState {
            current: current.get(),
        },
    )
    .into_view()
}
