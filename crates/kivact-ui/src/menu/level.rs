//! Role: One level of an open menu: its surface and its rows, submenus included.

use crate::control_scope::leave_groups;
use crate::layer::with_recipe_style;
use crate::menu::look::{MenuKind, MenuPartState, MenuRowState, MenuSurfaceState, MenuTheme};
use kivact_core::custom::Part;
use kivact_core::state::{ItemKey, Value, memo};
use kivact_core::style::{style, use_theme};
use kivact_core::view::{
    Element, IntoView, NodeRef, Placement, SurfacePlacement, Variants, View, ViewFn, column,
    for_each, node, overlay, overlay_at, scroll, text,
};
use kivact_interaction::{
    MenuApi as Behavior, MenuCheck, MenuEntry, MenuItemKind, MenuItemState, MenuOrigin, MenuRow,
};

/// What an item row shows, from its entry and its state.
pub(super) type ItemContent<K> = ViewFn<(Value<MenuEntry<K>>, Value<MenuItemState>)>;

/// One level of the open menu: where and how its surface shows.
pub(super) struct Level<K: ItemKey> {
    pub(super) behavior: Behavior<K>,
    pub(super) anchor: NodeRef,
    pub(super) placement: SurfacePlacement,
    /// The surface is at least as wide as its anchor.
    pub(super) fits_anchor: bool,
    pub(super) kind: MenuKind,
    pub(super) is_submenu: bool,
    pub(super) width: Option<Value<f64>>,
    /// The surface's name; `None` when it is labelled by the anchor.
    pub(super) name: Option<Value<String>>,
    pub(super) variants: Variants,
}

/// The input tracking of a heading, a separator or an inset box.
fn menu_part(kind: MenuKind) -> Part<MenuPartState> {
    kivact_core::custom::part(move |input| MenuPartState { input, kind })
}

/// The theme's inset box before an inset row's content, while `entry` is
/// inset and has no mark in that place.
fn inset_box<K: 'static>(entry: Value<MenuEntry<K>>, kind: MenuKind, variants: &Variants) -> View {
    let variants = variants.clone();
    let leading_marks = use_theme()
        .get()
        .ext::<MenuTheme>()
        .layout_value()
        .of(kind)
        .leading_marks;
    kivact_core::view::show(
        move || entry.with(|entry| entry.is_inset() && !(leading_marks && entry.check().is_some())),
        move || {
            let part = menu_part(kind);
            let state = part.state();
            with_recipe_style(
                node().part(part),
                |r: &MenuTheme| r.inset_recipe(),
                &variants,
                move || state.get(),
            )
        },
    )
    .into_view()
}

/// The default content of an item row: its mark, icon, label and
/// description, shortcut and submenu chevron.
fn item_content<K: Clone + 'static>(
    entry: Value<MenuEntry<K>>,
    state: Value<MenuRowState>,
    variants: &Variants,
) -> View {
    let checkable = entry.with_untracked(|e| e.check().is_some());
    let submenu = entry.with_untracked(|e| e.item_kind() == Some(MenuItemKind::Submenu));
    let mark = checkable.then(|| {
        let shown = move || match entry.get().check() {
            Some(MenuCheck::Radio(true)) => Some("menu-radio"),
            Some(MenuCheck::Checkbox(true)) => Some("check"),
            Some(MenuCheck::Radio(false) | MenuCheck::Checkbox(false)) | None => None,
        };
        with_recipe_style(
            node(),
            |r: &MenuTheme| r.check_recipe(),
            variants,
            move || state.get(),
        )
        .child(kivact_core::view::dynamic(shown, |name| {
            name.map(|name| kivact_core::view::icon(name))
        }))
    });
    let chevron = submenu.then(|| {
        with_recipe_style(
            node(),
            |r: &MenuTheme| r.submenu_recipe(),
            variants,
            move || state.get(),
        )
        .child(kivact_core::view::icon("chevron-right"))
    });
    let shortcuts = variants.clone();
    let lines = variants.clone();
    let shortcut = kivact_core::view::dynamic(
        move || entry.get().shortcut().to_owned(),
        move |text_value| {
            (!text_value.is_empty()).then(|| {
                with_recipe_style(
                    node(),
                    |r: &MenuTheme| r.shortcut_recipe(),
                    &shortcuts,
                    move || state.get(),
                )
                .child(text(text_value))
            })
        },
    );
    (
        mark,
        crate::helpers::item_icon(move || entry.get().icon().cloned()),
        crate::helpers::label_and_description(
            move || entry.get().label(),
            move || entry.get().description(),
            move |line| {
                with_recipe_style(
                    line,
                    |r: &MenuTheme| r.description_recipe(),
                    &lines,
                    move || state.get(),
                )
            },
        ),
        shortcut,
        chevron,
    )
        .into_view()
}

/// The surface of `level` with its rows, mounted while the level is open.
pub(super) fn surface<K: ItemKey>(level: Level<K>, slot: Option<ItemContent<K>>) -> View {
    let Level {
        behavior,
        anchor,
        placement,
        fits_anchor,
        kind,
        is_submenu,
        width,
        name,
        variants,
    } = level;
    let origin = behavior.origin();
    let at_pointer = memo(move || {
        !is_submenu
            && kind == MenuKind::Context
            && matches!(origin.get(), Some(MenuOrigin::Pointer(_)))
    });
    let build = std::rc::Rc::new(move |at_pointer: bool| {
        let part = behavior.content();
        let state = part.state();
        let rows = {
            let (slot, variants) = (slot.clone(), variants.clone());
            leave_groups(move || menu_rows(behavior, kind, slot, variants))
        };
        let content = with_recipe_style(
            scroll(column(rows)),
            if is_submenu {
                |r: &MenuTheme| r.sub_surface_recipe()
            } else {
                |r: &MenuTheme| r.surface_recipe()
            },
            &variants,
            move || {
                let state = state.get();
                MenuSurfaceState {
                    input: state.input,
                    open: state.open,
                    kind,
                    side: placement.side,
                }
            },
        )
        .style(move || match width {
            Some(width) => style().width(width.get()),
            None => style(),
        });
        let layer = if at_pointer {
            overlay_at(
                move || match origin.get() {
                    Some(MenuOrigin::Pointer(point)) => point,
                    _ => kivact_core::geometry::Point::new(0.0, 0.0),
                },
                placement.side,
                content,
            )
        } else if fits_anchor && width.is_none() {
            overlay(anchor, placement.side, content).at_least_anchor_width()
        } else {
            overlay(anchor, placement.side, content)
        };
        let layer = layer.placed(placement).with_node(|node| node.part(part));
        match name {
            Some(name) => layer.name(name),
            None => layer.with_node(|node| node.labelled_by(anchor)),
        }
    });
    kivact_core::view::show(behavior.is_open(), move || {
        let build = build.clone();
        kivact_core::view::dynamic(at_pointer, move |at_pointer| build(at_pointer))
    })
    .into_view()
}

// xtask-allow(state): independent: the settings of one level, fixed when its rows are built
/// What every row of one level is drawn with.
struct Rows<K: ItemKey> {
    behavior: Behavior<K>,
    kind: MenuKind,
    slot: Option<ItemContent<K>>,
    looks: Variants,
    /// A disabled row keeps the focus and says why it is disabled.
    retain_disabled_focus: bool,
}

/// Render the keyed rows belonging to one actual menu level.
fn menu_rows<K: ItemKey>(
    behavior: Behavior<K>,
    kind: MenuKind,
    slot: Option<ItemContent<K>>,
    variants: Variants,
) -> View {
    let retain_disabled_focus = use_theme()
        .get()
        .ext::<kivact_interaction::InteractionPolicy>()
        .menu
        .disabled_focus
        == kivact_interaction::DisabledMenuFocus::Retain;
    let rows = Rows {
        behavior,
        kind,
        slot,
        looks: variants,
        retain_disabled_focus,
    };
    for_each(
        behavior.entries(),
        |(key, _)| key.clone(),
        move |entry| {
            let row = entry.with_untracked(|entry| entry.0.clone());
            match row {
                MenuRow::Item {
                    key,
                    kind: item_kind,
                } => menu_item(&rows, key, item_kind == MenuItemKind::Submenu, entry),
                MenuRow::Label(_) => {
                    let part = menu_part(rows.kind);
                    let state = part.state();
                    let data = memo(move || entry.get().1);
                    with_recipe_style(
                        kivact_core::view::row((
                            inset_box(data, rows.kind, &rows.looks),
                            text(move || entry.get().1.label()),
                        ))
                        .part(part),
                        |r: &MenuTheme| r.label_recipe(),
                        &rows.looks,
                        move || state.get(),
                    )
                    .into_view()
                }
                MenuRow::Separator(_) => {
                    let part = menu_part(rows.kind);
                    let state = part.state();
                    with_recipe_style(
                        node().part(part).role(kivact_core::view::Role::Separator),
                        |r: &MenuTheme| r.separator_recipe(),
                        &rows.looks,
                        move || state.get(),
                    )
                    .into_view()
                }
            }
        },
    )
    .into_view()
}

/// Render one enabled or disabled item and its optional recursive submenu.
fn menu_item<K: ItemKey>(
    rows: &Rows<K>,
    key: K,
    submenu: bool,
    entry: Value<(MenuRow<K>, MenuEntry<K>)>,
) -> View {
    let Rows {
        behavior,
        kind,
        slot,
        looks,
        retain_disabled_focus,
    } = rows;
    let (behavior, kind) = (*behavior, *kind);
    let part = behavior.item(key.clone());
    let item_state = part.state();
    let anchor = kivact_core::view::node_ref();
    let data = memo(move || entry.get().1);
    let row_state = memo(move || MenuRowState {
        item: item_state.get(),
        kind,
    });
    let content = match slot {
        Some(slot) => slot.call((data, item_state)),
        None => item_content(data, row_state, looks),
    };
    let row = with_recipe_style(
        node()
            .node_ref(anchor)
            .part(part)
            .child(inset_box(data, kind, looks))
            .child(content),
        |r: &MenuTheme| r.item_recipe(),
        looks,
        move || row_state.get(),
    );
    let row = if *retain_disabled_focus {
        let reason = memo(move || {
            data.with(|entry| {
                if entry.is_disabled() {
                    entry.disabled_reason()
                } else {
                    None
                }
            })
        });
        crate::tooltip(move || reason.get().unwrap_or_default(), row)
            .enabled(move || {
                reason.with(|reason| reason.as_ref().is_some_and(|reason| !reason.is_empty()))
            })
            .placement(Placement::End)
            .into_view()
    } else {
        row.into_view()
    };
    let child = submenu.then(|| {
        surface(
            Level {
                behavior: behavior.submenu(key),
                anchor,
                placement: use_theme()
                    .get()
                    .ext::<MenuTheme>()
                    .layout_value()
                    .of(kind)
                    .submenu,
                fits_anchor: false,
                kind,
                is_submenu: true,
                width: None,
                name: Some(memo(move || entry.get().1.label())),
                variants: looks.clone(),
            },
            slot.clone(),
        )
    });
    (row, child).into_view()
}
