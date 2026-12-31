//! Role: Container chrome of a dock: the tab strip, inline rename and the container menu.
use crate::color::{ACCENT, HAIR, ISLAND, MUTED, STRONG, TEXT_HIGH};

use kivact::interaction::{ListItem, MenuEntry};
use kivact::ui::ButtonVariant;
use kivact::view::Element;
use kivact::view::IntoView;

use std::hash::Hash;
use std::rc::Rc;

use kivact::i18n::message_with;
use kivact::interaction::{
    DragCoordinates, DragPhase, DragUpdate, ListApi, ListOptions, Selection, use_drag,
    use_list as make_list,
};
use kivact::state::callback;
use kivact::state::{Callback, Value, binding, memo, signal, var};
use kivact::style::{Align, Cursor, FlexDirection, Overflow, style};
use kivact::view::{
    ButtonPress, Handled, Key, MouseButton, PointerPhase, Role, View, dynamic, for_each, node_ref,
    show,
};
use kivact::view::{column, icon, node, row, text};

use super::data::{DockCx, DockGesture, MenuInput, TabDrag, Texts};
use super::geometry::{STRIP, drop_target};
use super::items::{ChromeDisplay, Item};
use super::model::{DockLayout, DockPlacement, DockSide, DockTab, DockTabs};

/// Pixels a pressed tab must travel before it becomes a drag.
const DRAG_THRESHOLD: f64 = 5.0;
/// The narrowest a tab gets in a crowded strip: its padding, icon, gaps and
/// close button, plus room for the label's ellipsis.
const TAB_MIN_WIDTH: f64 = 76.0;

/// Application entries for the menu of a container.
type AppEntries<K, C> = Rc<dyn Fn(&DockTabs<K>) -> Vec<MenuEntry<C>>>;

/// The application's entries for a container menu and its callback.
pub(super) struct AppMenu<K: kivact::state::ItemKey, C: 'static> {
    pub(super) entries: AppEntries<K, C>,
    pub(super) choose: Callback<(K, C)>,
}

impl<K: kivact::state::ItemKey, C: 'static> Clone for AppMenu<K, C> {
    fn clone(&self) -> Self {
        Self {
            entries: self.entries.clone(),
            choose: self.choose,
        }
    }
}

pub(super) fn container<K: kivact::state::ItemKey>(cx: DockCx<K>, item: Value<Item<K>>) -> View {
    let tabs = memo(move || match item.with(Clone::clone) {
        Item::Chrome { tabs, .. } => tabs,
        _ => DockTabs {
            tabs: Vec::new(),
            active: None,
        },
    });
    let maximized = maximized(item);
    let title = memo(move || {
        tabs.with(|tabs| {
            tabs.active_tab()
                .map(|tab| tab.title.clone())
                .unwrap_or_default()
        })
    });
    let list = memo(move || tabs.with(|tabs| tabs.tabs.clone()));
    let active = memo(move || tabs.with(|tabs| tabs.active.clone()));
    let group = tab_group(cx, list, active);
    let strip = node()
        .part(group.list())
        .role(Role::TabList)
        .child(for_each(
            list,
            |tab| tab.id.clone(),
            move |tab| tab_view(cx, group, tab.get_untracked().id, tab),
        ))
        .name(message_with(
            "creative.dock.tabs",
            "{title} tabs",
            move || [("title", title.get())],
        ))
        .style(
            style()
                .flex_direction(FlexDirection::Row)
                .flex_grow(1)
                .min_width(0)
                .gap(2)
                .align_items(Align::End)
                .overflow(Overflow::Hidden),
        );
    let menu = cx.shared().menu.call(MenuInput {
        cx,
        tabs,
        maximized,
        title,
    });
    column((
        row((strip, menu)).style(
            style()
                .height(STRIP)
                .flex_shrink(0)
                .padding_x(4)
                .gap(4)
                .align_items(Align::Center)
                .background(crate::color::HEADER)
                .border_bottom(1, crate::color::HAIR),
        ),
        node().style(style().flex_grow(1)),
    ))
    .role(Role::Group)
    .name(message_with(
        "creative.dock.container",
        "{title} container",
        move || [("title", title.get())],
    ))
    .hidden(move || !item.with(Item::shown))
    .style(move || item.with(Item::frame).absolute(0.0, 0.0))
    .on_key_default(move |event| match active.get() {
        Some(id) => cx.maximize_key(&id, &event),
        None => Handled::No,
    })
    .style(move || container_style(maximized))
    .into_view()
}

/// Whether the container is shown maximized in the flattened layout.
fn maximized<K: kivact::state::ItemKey>(item: Value<Item<K>>) -> Value<bool> {
    memo(move || {
        matches!(
            item.with(Clone::clone),
            Item::Chrome {
                display: ChromeDisplay::Maximized,
                ..
            }
        )
    })
}

/// Whether this tab is the one being renamed.
fn renaming<K: kivact::state::ItemKey>(
    cx: DockCx<K>,
    key: kivact::state::Var<K>,
) -> impl Fn() -> bool + Copy + 'static {
    move || {
        matches!(
            cx.gesture.get(),
            DockGesture::Renaming(renamed) if renamed == key.get()
        )
    }
}

/// Whether this tab is the one being dragged.
fn dragged<K: kivact::state::ItemKey>(
    cx: DockCx<K>,
    key: kivact::state::Var<K>,
) -> impl Fn() -> bool + Copy + 'static {
    move || {
        matches!(
            cx.gesture.get(),
            DockGesture::Dragging(drag) if drag.source == key.get()
        )
    }
}

/// The tab label's box: it shrinks in the strip, and a label too wide for it ends in "…".
fn label_style() -> kivact::style::Style {
    style()
        .flex_shrink(1)
        .min_width(0)
        .text_wrap(false)
        .text_overflow(kivact::style::TextOverflow::Ellipsis)
}

fn tab_view<K: kivact::state::ItemKey>(
    cx: DockCx<K>,
    group: ListApi<K>,
    id: K,
    tab: Value<DockTab<K>>,
) -> View {
    let texts = cx.shared().texts;
    let key = var(id.clone());
    let title = memo(move || tab.with(|tab| tab.title.clone()));
    let member = group.item(id.clone());
    let member_ref = kivact::view::node_ref();
    let member = kivact::custom::Part::new(member.state(), move |node| {
        node.part(member).node_ref(member_ref)
    });
    let member_state = member.state();
    cx.register_rect(id, member_ref.rect());
    let renaming = renaming(cx, key);
    let tab_drag = tab_drag(cx, key, renaming);
    let start_rename = move || cx.rename.edit(key.get());
    let dragged = dragged(cx, key);
    let glyph_ref = node_ref();
    let glyph_rect = glyph_ref.rect();
    let glyph = dynamic(
        move || tab.with(|tab| tab.icon.clone()),
        move |glyph| match glyph {
            Some(glyph) => icon(glyph).node_ref(glyph_ref).into_view(),
            None => node().hidden(true).into_view(),
        },
    );
    let label = show(
        move || !renaming(),
        move || text(title).style(label_style()),
    );
    let editor = rename_editor(cx, key, title, member_ref, texts, renaming);
    let close = close_tab(cx, key, title, tab);
    let selected = memo(move || member_state.get().selected);
    let member = kivact::custom::Part::new(member.state(), move |node| {
        node.part(member)
            .role(Role::Tab)
            .name(title)
            .selected(selected)
            // A rename double-click keeps focus in the inline field.
            .on_press(move || {
                if !renaming() {
                    group.choose(key.get());
                }
            })
    });
    node()
        .part(member)
        .child((glyph, label, editor, close))
        .on_pointer_default(move |event| {
            if matches!(
                event.phase(),
                PointerPhase::Down(ButtonPress {
                    button: MouseButton::Primary,
                    clicks: 2..
                })
            ) {
                tab_drag.cancel();
                cx.gesture.set(DockGesture::Idle);
                // The panel's icon maximizes, its title renames.
                if glyph_rect
                    .get()
                    .is_some_and(|rect| rect.contains(event.window_pos()))
                {
                    cx.toggle_maximize(&key.get());
                } else {
                    start_rename();
                }
                return Handled::Yes;
            }
            Handled::No
        })
        // After the tab's selection, which the press reaches first.
        .part(tab_drag.source(()))
        // Before the tab's own activation keys, so Ctrl+Space is not a press.
        // Escape during a drag reaches the drag's source, which ends it.
        .on_key(move |event| match event.key() {
            Key::F(2) if !renaming() => {
                start_rename();
                Handled::Yes
            }
            _ if renaming() => Handled::No,
            _ => cx.maximize_key(&key.get(), &event),
        })
        .style(move || tab_style(dragged()))
        .into_view()
}

/// Where a menu command puts the tab in another container.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Beside {
    /// Into its tab strip.
    Tabs,
    /// Into a new container on this side of it.
    Side(DockSide),
}

/// A built-in container command.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Builtin {
    Close,
    CloseOthers,
    CloseContainer,
    Maximize,
    /// Move the tab one place within its strip: `-1` left, `1` right.
    Shift(isize),
    /// Move the tab into a new container beside its own.
    Split(DockSide),
    /// Move the tab to the container at this index among the other containers.
    MoveTo(usize, Beside),
    /// Move the tab to a whole edge of the dock.
    MoveToEdge(DockSide),
    /// Submenu parents. They open instead of being chosen.
    MoveToMenu,
    MoveToContainer(usize),
    MoveToEdgeMenu,
}

/// The key of a container menu entry.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) enum DockCommand<C> {
    App(C),
    Builtin(Builtin),
}

const SIDES: [DockSide; 4] = [
    DockSide::Left,
    DockSide::Right,
    DockSide::Top,
    DockSide::Bottom,
];

/// The containers a tab can move to, as the container's menu lists them: every
/// container but the one of `tabs`.
fn others<'a, K: Clone + Eq + Hash>(
    layout: &'a DockLayout<K>,
    tabs: &DockTabs<K>,
) -> Vec<&'a DockTabs<K>> {
    layout
        .containers()
        .into_iter()
        .filter(|other| *other != tabs)
        .collect()
}

pub(super) fn container_menu<K, C>(input: MenuInput<K>, app: Option<AppMenu<K, C>>) -> View
where
    K: kivact::state::ItemKey,
    C: kivact::state::ItemKey,
{
    let MenuInput {
        cx,
        tabs,
        maximized,
        title,
    } = input;
    let texts = cx.shared().texts;
    let entries = memo({
        let app = app.clone();
        move || {
            let mut entries = Vec::new();
            let tabs = tabs.get();
            if let Some(app) = &app {
                entries.extend(
                    (app.entries)(&tabs)
                        .into_iter()
                        .map(|entry| entry.map_key(&DockCommand::App)),
                );
                if !entries.is_empty() {
                    entries.push(MenuEntry::separator());
                }
            }
            let maximized = maximized.get();
            let layout = cx.current.get();
            builtin_entries(&mut entries, &layout, &tabs, maximized, texts);
            entries
        }
    });
    let choose = callback(move |command| {
        let tabs = tabs.get();
        let Some(id) = tabs.active.clone() else {
            return;
        };
        match command {
            DockCommand::App(command) => {
                if let Some(app) = &app {
                    app.choose.call((id, command));
                }
            }
            DockCommand::Builtin(command) => run(cx, id, &tabs, command),
        }
    });
    let trigger = kivact::ui::button(message_with(
        "creative.dock.menu",
        "{title} panel menu",
        move || [("title", title.get())],
    ))
    .hide_label(true)
    .icon(icon("menu"))
    .variant(ButtonVariant::Ghost)
    .with_node(move |node| node.style(style().width(24).height(22).padding(0).flex_shrink(0)));
    kivact::ui::menu("", entries)
        .on_activate(move |value| choose.try_call(value))
        .placement(kivact::view::Placement::Below.offset(0.0))
        .attach(trigger)
        .into_view()
}

fn builtin_entries<K: Clone + Eq + Hash, C>(
    entries: &mut Vec<MenuEntry<DockCommand<C>>>,
    layout: &DockLayout<K>,
    tabs: &DockTabs<K>,
    maximized: bool,
    texts: Texts,
) {
    let item = |command: Builtin, label: Value<String>| {
        MenuEntry::item(DockCommand::Builtin(command), label.get())
    };
    let active = tabs.active_tab();
    let position = active.and_then(|a| tabs.tabs.iter().position(|t| t.id == a.id));
    let several = tabs.tabs.len() > 1;
    entries.push(
        item(Builtin::Close, texts.close_panel).disabled(!active.is_some_and(|tab| tab.closable)),
    );
    entries.push(
        item(Builtin::CloseOthers, texts.close_others).disabled(
            !tabs
                .tabs
                .iter()
                .any(|tab| Some(&tab.id) != tabs.active.as_ref() && tab.closable),
        ),
    );
    entries.push(
        item(Builtin::CloseContainer, texts.close_container)
            .disabled(!tabs.tabs.iter().any(|tab| tab.closable)),
    );
    entries.push(MenuEntry::separator());
    entries.push(
        item(
            Builtin::Maximize,
            if maximized {
                texts.restore
            } else {
                texts.maximize
            },
        )
        .with_shortcut(texts.maximize_shortcut.get()),
    );
    entries
        .push(item(Builtin::Shift(-1), texts.move_left).disabled(!position.is_some_and(|p| p > 0)));
    entries.push(
        item(Builtin::Shift(1), texts.move_right)
            .disabled(!position.is_some_and(|p| p + 1 < tabs.tabs.len())),
    );
    entries.push(MenuEntry::separator());
    for side in SIDES {
        entries.push(item(Builtin::Split(side), texts.split(side)).disabled(!several || maximized));
    }
    let others = others(layout, tabs);
    let mut targets = Vec::new();
    for (index, other) in others.iter().enumerate() {
        let title = other
            .active_tab()
            .map(|tab| tab.title.clone())
            .unwrap_or_default();
        let mut children = vec![item(Builtin::MoveTo(index, Beside::Tabs), texts.into_tabs)];
        children.extend(
            SIDES.map(|side| item(Builtin::MoveTo(index, Beside::Side(side)), texts.side(side))),
        );
        targets.push(MenuEntry::submenu(
            DockCommand::Builtin(Builtin::MoveToContainer(index)),
            title,
            children,
        ));
    }
    targets.push(MenuEntry::submenu(
        DockCommand::Builtin(Builtin::MoveToEdgeMenu),
        texts.edge.get(),
        SIDES
            .map(|side| item(Builtin::MoveToEdge(side), texts.side(side)))
            .into(),
    ));
    entries.push(
        MenuEntry::submenu(
            DockCommand::Builtin(Builtin::MoveToMenu),
            texts.move_to.get(),
            targets,
        )
        .disabled(maximized || (others.is_empty() && !several)),
    );
}

fn run<K: kivact::state::ItemKey>(cx: DockCx<K>, id: K, tabs: &DockTabs<K>, command: Builtin) {
    match command {
        Builtin::Close => cx.close(|layout| layout.close(&id).into_iter().collect()),
        Builtin::CloseOthers => cx.close(|layout| layout.close_others(&id)),
        Builtin::CloseContainer => cx.close(|layout| layout.close_container(&id)),
        Builtin::Maximize => cx.toggle_maximize(&id),
        Builtin::Shift(step) => {
            let Some(index) = tabs
                .tabs
                .iter()
                .position(|tab| tab.id == id)
                .and_then(|position| position.checked_add_signed(step))
            else {
                return;
            };
            cx.edit(|layout| {
                layout.move_tab(
                    &id,
                    DockPlacement::Tabs {
                        container: id.clone(),
                        index: Some(index),
                    },
                )
            });
        }
        Builtin::Split(side) => {
            cx.edit(|layout| {
                layout.move_tab(
                    &id,
                    DockPlacement::Split {
                        container: id.clone(),
                        side,
                    },
                )
            });
        }
        Builtin::MoveTo(index, beside) => {
            cx.edit(|layout| {
                let Some(container) = others(layout, tabs)
                    .get(index)
                    .and_then(|other| other.active_tab().or(other.tabs.first()))
                    .map(|tab| tab.id.clone())
                else {
                    return false;
                };
                let to = match beside {
                    Beside::Tabs => DockPlacement::Tabs {
                        container,
                        index: None,
                    },
                    Beside::Side(side) => DockPlacement::Split { container, side },
                };
                layout.move_tab(&id, to)
            });
        }
        Builtin::MoveToEdge(side) => {
            cx.edit(|layout| layout.move_tab(&id, DockPlacement::Edge(side)));
        }
        Builtin::MoveToMenu | Builtin::MoveToContainer(_) | Builtin::MoveToEdgeMenu => {}
    }
}

/// Bind native tab-list selection to the application-owned dock layout.
fn tab_group<K: kivact::state::ItemKey>(
    cx: DockCx<K>,
    list: Value<Vec<DockTab<K>>>,
    active: Value<Option<K>>,
) -> ListApi<K> {
    let selected = binding(active, move |key: Option<K>| {
        if let Some(key) = key {
            cx.edit(|layout| layout.activate(&key));
        }
    });
    make_list(
        move || {
            list.with(|tabs| {
                tabs.iter()
                    .map(|tab| ListItem::new(tab.id.clone(), tab.title.clone()))
                    .collect::<Vec<_>>()
            })
        },
        Selection::Single(selected),
        ListOptions::tabs(),
    )
}

/// Route tab dragging and its final layout write through the existing dock context.
fn tab_drag<K: kivact::state::ItemKey>(
    cx: DockCx<K>,
    key: kivact::state::Var<K>,
    renaming: impl Fn() -> bool + Copy + 'static,
) -> kivact::interaction::DragApi<()> {
    use_drag::<()>(DragCoordinates::Window)
        // The drag (and its pointer capture) starts once the pointer has
        // moved past the threshold; DragApi's Pending state owns that.
        .slop(DRAG_THRESHOLD)
        .disabled(renaming)
        .on_update(move |update: DragUpdate<()>| {
            let id = key.get();
            let target = cx.root.get().and_then(|root| {
                cx.current.with(|layout| {
                    drop_target(layout, root, update.pos, &id, |tab| cx.tab_rect(tab))
                })
            });
            cx.gesture
                .set(DockGesture::Dragging(TabDrag { source: id, target }));
        })
        .on_end(move |update: DragUpdate<()>| {
            if update.phase == DragPhase::Cancel {
                cx.gesture.set(DockGesture::Idle);
                return;
            }
            let target = cx.gesture.with(|gesture| match gesture {
                DockGesture::Dragging(drag) => drag.target.as_ref().map(|t| t.placement.clone()),
                _ => None,
            });
            cx.gesture.set(DockGesture::Idle);
            if let Some(placement) = target {
                cx.edit(|layout| layout.move_tab(&key.get(), placement));
            }
        })
}

/// Mount the actual inline rename field and restore the tab's focus after editing.
fn rename_editor<K: kivact::state::ItemKey>(
    cx: DockCx<K>,
    key: kivact::state::Var<K>,
    title: Value<String>,
    member_ref: kivact::view::NodeRef,
    texts: Texts,
    renaming: impl Fn() -> bool + Copy + 'static,
) -> View {
    show(renaming, move || {
        node()
            .part(
                cx.rename
                    .field(key.get(), texts.rename, signal(title.get_untracked()))
                    .on_commit(move |name| {
                        cx.edit(|layout| layout.rename(&key.get(), name));
                    })
                    .return_focus(member_ref)
                    .control(),
            )
            .style(style().width(120).height(22))
    })
    .into_view()
}

/// Keep tab-close activation isolated from drag and rename input.
fn close_tab<K: kivact::state::ItemKey>(
    cx: DockCx<K>,
    key: kivact::state::Var<K>,
    title: Value<String>,
    tab: Value<DockTab<K>>,
) -> kivact::ui::Button {
    kivact::ui::button(message_with(
        "creative.dock.close_tab",
        "Close {title}",
        move || [("title", title.get())],
    ))
    .hide_label(true)
    .icon(icon("x"))
    .variant(ButtonVariant::Ghost)
    .with_node(move |node| node.hidden(move || !tab.with(|tab| tab.closable)))
    .with_node(move |node| node.style(style().size(16, 16).padding(0).border_radius(4)))
    // Presses on the close button never start a tab drag or rename.
    .with_node(move |node| {
        node.on_pointer_default(|event| {
            if matches!(event.phase(), PointerPhase::Down(_)) {
                Handled::Yes
            } else {
                Handled::No
            }
        })
    })
    .on_press(move || {
        let id = key.get();
        cx.close(|layout| layout.close(&id).into_iter().collect());
    })
}

/// Derive tab chrome from the current theme and actual drag observation.
fn tab_style(dragged: bool) -> kivact::style::Style {
    style()
        .flex_direction(FlexDirection::Row)
        .height(STRIP - 6.0)
        .padding_x(8)
        .gap(6)
        // A tab shrinks in a narrow strip, but keeps room for its icon and
        // the start of its label, which then ends in "…".
        .flex_shrink(1)
        .min_width(TAB_MIN_WIDTH)
        .align_items(Align::Center)
        .border_radius(5)
        .color(MUTED)
        .cursor(Cursor::Grab)
        .opacity(if dragged { 0.55 } else { 1.0 })
        .selected(style().background(STRONG).color(TEXT_HIGH))
        .hover(style().color(TEXT_HIGH))
}

/// Draw the theme surface and actual maximized container border.
fn container_style(maximized: Value<bool>) -> kivact::style::Style {
    style()
        .background(ISLAND)
        .border(1, if maximized.get() { ACCENT } else { HAIR })
        .border_radius(5)
        .overflow(Overflow::Hidden)
}
