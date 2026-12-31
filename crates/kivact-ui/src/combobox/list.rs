//! Role: The options of a combobox: in the layout, in its popup or in a touch sheet.

use super::look::{ComboboxSurfaceState, ComboboxTheme};
use super::setup::{Face, Model};
use crate::control_scope::leave_groups;
use crate::layer::with_recipe_style;
use crate::select::rows::OptionRows;
use crate::text_input;
use kivact_core::custom::PartState;
use kivact_core::i18n::message;
use kivact_core::state::{ItemKey, Value, binding, memo};
use kivact_core::style::style;
use kivact_core::task::AsyncState;
use kivact_core::view::{
    Element, IntoView, Key, Node, NodeRef, Overlay, Placement, SurfacePlacement, View, column,
    node_ref, overlay, scroll, show, text,
};

/// The options of one combobox with their look.
#[derive(Clone)]
pub(super) struct Suggestions<K: ItemKey> {
    pub(super) model: Model<K>,
    pub(super) face: Face<K>,
    /// The editor that keeps the focus while the list is used.
    pub(super) input: NodeRef,
}

impl<K: ItemKey> Suggestions<K> {
    /// The list with `top` over it. `side` is where the popup around them
    /// opens, `None` in the layout or in a sheet.
    pub(super) fn surface(&self, top: Option<View>, side: Option<Placement>) -> Node {
        with_recipe_style(
            // It shrinks with the space the window leaves for the popup.
            column((top, self.list(false), self.nothing_found())).style(style().min_height(0)),
            |r: &ComboboxTheme| r.surface_recipe(),
            &self.face.variants,
            move || ComboboxSurfaceState { side },
        )
    }

    fn list(&self, in_sheet: bool) -> View {
        let (list, face) = (self.model.list, &self.face);
        let rows = OptionRows {
            items: list.visible_items(),
            content: face.item.clone(),
            separators: face.separators,
            variants: face.variants.clone(),
            sheet: in_sheet.then_some(face.size),
        }
        .view(move |key| list.item(key), |_| None);
        with_recipe_style(
            scroll(column(rows)),
            |r: &ComboboxTheme| r.list_recipe(),
            &face.variants,
            PartState::default,
        )
        .with_node(|node| node.part(list.content_for(self.input)))
        .name(face.name)
        .into_view()
    }

    /// Why the list is empty: no match, or a search still running or failed.
    fn nothing_found(&self) -> View {
        let list = self.model.list;
        let (status, empty) = (list.search_status(), self.face.empty);
        let loading = message("combobox.loading", "Loading…");
        let failed = message("combobox.failed", "Could not load suggestions.");
        let shown = memo(move || match status.get() {
            AsyncState::Pending => loading.get(),
            AsyncState::Failed(_) => failed.get(),
            AsyncState::Idle | AsyncState::Ready(()) => empty.get(),
        });
        let variants = self.face.variants.clone();
        show(
            move || list.visible().with(Vec::is_empty),
            move || {
                with_recipe_style(
                    text(shown),
                    |r: &ComboboxTheme| r.empty_recipe(),
                    &variants,
                    PartState::default,
                )
            },
        )
        .into_view()
    }

    /// The popup at the frame `anchor`.
    pub(super) fn popup(self, anchor: NodeRef, placement: SurfacePlacement) -> View {
        let list = self.model.list;
        let (shown, in_sheet) = (list.is_open(), list.is_sheet_open());
        show(
            move || shown.get() && !in_sheet.get(),
            move || {
                let list_of = self.clone();
                let surface = leave_groups(move || list_of.surface(None, Some(placement.side)));
                place(anchor, placement, surface, 0.0).on_dismiss(move |_| list.hide())
            },
        )
        .into_view()
    }

    /// The editor and the list in a drawer, shown after a touch.
    pub(super) fn sheet(self, placeholder: Value<String>) -> View {
        let list = self.model.list;
        let open = binding(list.is_sheet_open(), move |shown| {
            if !shown {
                list.hide();
            }
        });
        let input = node_ref();
        let name = self.face.name;
        let in_sheet = Self { input, ..self };
        crate::dialog(name, open)
            .kind(crate::dialog::DialogKind::Drawer(
                kivact_core::geometry::Edge::Bottom,
            ))
            .drag_handle(true)
            .initial_focus(input)
            .content(move || {
                let editor = text_input(list.query())
                    .label(message("combobox.sheet_search", "Search options"))
                    .node_ref(input)
                    .disabled(in_sheet.face.disabled)
                    .placeholder(placeholder)
                    .forward_keys(vec![
                        Key::ArrowUp,
                        Key::ArrowDown,
                        Key::Enter,
                        Key::Escape,
                        Key::Backspace,
                    ])
                    .with_node(move |node| node.part(list.input_for(input)));
                column((editor, in_sheet.list(true), in_sheet.nothing_found()))
            })
            .into_view()
    }
}

/// `surface` at `anchor`, at least `overhang` px wider than it.
pub(super) fn place(
    anchor: NodeRef,
    placement: SurfacePlacement,
    surface: View,
    overhang: f64,
) -> Overlay {
    overlay(anchor, placement.side, surface)
        .placed(placement)
        .wider_than_anchor(overhang)
}
