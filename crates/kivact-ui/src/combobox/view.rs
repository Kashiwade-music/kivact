//! Role: The combobox component and how its editor, list and trigger meet.

use super::editor::Editor;
use super::layout::ComboboxLayout;
use super::list::{Suggestions, place};
use super::look::ComboboxTheme;
use super::setup::{Chips, Face, Model, Source};
use crate::SelectPresentation;
use crate::control_scope::{control_disabled, control_invalid, leave_groups};
use crate::control_semantics::ControlSemantics;
use crate::control_size::{ControlSize, default_control_size};
use crate::helpers::{open_while_enabled, placement_over};
use crate::select::rows::custom_content;
use crate::select::trigger::TriggerFace;
use kivact_core::custom::Caller;
use kivact_core::i18n::message;
use kivact_core::state::{Callback, IntoValue, Signal, Value, memo, signal};
use kivact_core::style::{style, use_theme};
use kivact_core::view::{
    EditPhase, Element, IntoView, Node, NodeRef, SurfacePlacement, View, WithPopup, column, node,
    node_ref, show, text, with_popup,
};
use kivact_interaction::{
    IntoSelection, ListItem, ListItemState, PopupApi, PopupCloseReason, use_popup,
};
use kivact_macros::component;
use std::time::Duration;

/// A field that searches `items` and edits the choice in `selected`.
///
/// `selected` is a `Signal<Option<K>>` for one choice or a `Signal<Vec<K>>`
/// for several. Typing filters the options by their labels; the arrow keys
/// move to an option and Enter chooses it. The focus stays in the field. With
/// several choices Enter adds or removes the option, the list stays open, and
/// Backspace in the empty field removes the last choice. Name it with `label`,
/// or put it in a [`field`](crate::field), which also marks it invalid or
/// disabled.
///
/// The props it shares with [`select`](crate::select) mean the same:
/// `placeholder`, `size`, `item`, `separators` (with
/// [`ListItem::with_group`]), `placement`, `open`, `clearable` (the user can
/// drop the choice, here with a button) and `on_edit`. Its own are:
///
/// - `layout` is where the field, the choice and the list are drawn, with the
///   options of each place: see [`ComboboxLayout`](crate::ComboboxLayout).
/// - `icon` is drawn before the text.
/// - `auto_highlight` makes the first match active, so that Enter chooses it
///   without an arrow key.
/// - `query` is the caller's own text of the field, and `free_text` keeps a
///   text that is no option.
/// - `filter` decides whether the typed text matches a label (by default it is
///   part of it, in any case), and `exclude_selected` leaves the chosen options
///   out of the list. `empty_text` is shown when nothing matches.
/// - `search` fetches the options for the typed text instead of filtering
///   `items`: at once when the list opens and `debounce` (150 ms) after typing.
///   A newer text or closing the list cancels it.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::{ComboboxLayout, combobox};
///
/// fn colors() -> impl IntoView {
///     let chosen = signal(Vec::<&str>::new());
///     let colors = vec![ListItem::new("red", "Red"), ListItem::new("green", "Green")];
///     combobox(colors, chosen)
///         .label("Colors")
///         .placeholder("Add a color")
///         .layout(ComboboxLayout::chips())
/// }
/// ```
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::combobox;
///
/// async fn find(text: String) -> kivact::Result<Vec<ListItem<String>>> {
///     Ok(vec![ListItem::new(text.clone(), text)])
/// }
///
/// fn city() -> impl IntoView {
///     combobox(Vec::new(), signal(None::<String>))
///         .label("City")
///         .search(find)
/// }
/// ```
#[component]
pub fn combobox<K: kivact_core::state::ItemKey, S: IntoSelection<K>>(
    items: Value<Vec<ListItem<K>>>,
    selected: S,
    label: Option<Value<String>>,
    placeholder: Option<Value<String>>,
    size: Option<Value<ControlSize>>,
    icon: Option<View>,
    item: Option<Rc<dyn Fn(Value<ListItem<K>>, Value<ListItemState>) -> View>>,
    #[prop(default = false)] separators: bool,
    placement: Option<SurfacePlacement>,
    open: Option<Signal<bool>>,
    query: Option<Signal<String>>,
    #[prop(default = false)] free_text: bool,
    #[prop(default = ComboboxLayout::field())] layout: ComboboxLayout,
    #[prop(default = false)] clearable: Value<bool>,
    #[prop(default = false)] auto_highlight: bool,
    #[prop(default = false)] exclude_selected: bool,
    empty_text: Option<Value<String>>,
    filter: Option<Rc<dyn Fn(&str, &str) -> bool>>,
    search: Option<
        Rc<dyn Fn(String) -> Pin<Box<dyn Future<Output = kivact_core::Result<Vec<ListItem<K>>>>>>>,
    >,
    #[prop(default = Duration::from_millis(150))] debounce: Value<Duration>,
    on_edit: Option<Callback<EditPhase>>,
    #[caller] caller: Caller,
) -> impl Element {
    let inline = matches!(layout, ComboboxLayout::Inline);
    let disabled = control_disabled(&caller);
    let open = open.unwrap_or_else(|| signal(inline));
    // An inline list stays; its options are disabled instead.
    let open = if inline {
        open
    } else {
        open_while_enabled(open, disabled)
    };
    let source = Source {
        items: if inline {
            disabled_with(items, disabled)
        } else {
            items
        },
        disabled: disabled.unwrap_or_else(|| false.into_value()),
        query,
        open,
        inline: inline || matches!(layout, ComboboxLayout::Trigger { .. }),
        auto_highlight,
        matcher: filter,
        exclude_selected,
        search,
        debounce,
    };
    // The caller's marks go to the trigger, which is the component's root, or
    // to the field inside the frame, which asks the groups itself.
    let semantics = ControlSemantics::of(&caller, label);
    let semantics = match &layout {
        ComboboxLayout::Trigger { .. } => semantics.beside_caller("combobox", &caller),
        _ => semantics.for_inner_control("combobox", &caller),
    };
    let face = Face {
        name: semantics.text(),
        empty: empty_text.unwrap_or_else(|| message("combobox.empty", "No results found.")),
        disabled: source.disabled,
        invalid: control_invalid(&caller).unwrap_or_else(|| false.into_value()),
        semantics,
        size: size.unwrap_or_else(default_control_size),
        variants: caller.variants(),
        item: item.map(custom_content),
        separators,
        free_text,
    };
    let input = node_ref();
    let theme = *use_theme().get().ext::<ComboboxTheme>().placement_value();
    let placement = placement_over(placement, theme);
    let popup = matches!(layout, ComboboxLayout::Trigger { .. }).then(|| use_popup(open));
    let model = Model::new(source, selected.into_selection(), on_edit, move || {
        if let Some(popup) = popup {
            popup.close(PopupCloseReason::Selection);
        }
    });
    Field {
        suggestions: Suggestions { model, face, input },
        icon,
        clearable,
        placement,
    }
    .view(layout, placeholder, popup)
}

/// `items`, all of them disabled while `disabled` is on.
fn disabled_with<K: kivact_core::state::ItemKey>(
    items: Value<Vec<ListItem<K>>>,
    disabled: Option<Value<bool>>,
) -> Value<Vec<ListItem<K>>> {
    let Some(disabled) = disabled else {
        return items;
    };
    memo(move || {
        let items = items.get();
        if disabled.get() {
            items.into_iter().map(|item| item.disabled(true)).collect()
        } else {
            items
        }
    })
}

/// The parts of every layout: the options, and what stands in the field.
struct Field<K: kivact_core::state::ItemKey> {
    suggestions: Suggestions<K>,
    icon: Option<View>,
    clearable: Value<bool>,
    placement: SurfacePlacement,
}

impl<K: kivact_core::state::ItemKey> Field<K> {
    /// The parts where `layout` puts them; `popup` is that of a trigger.
    fn view(
        self,
        layout: ComboboxLayout,
        placeholder: Option<Value<String>>,
        popup: Option<PopupApi>,
    ) -> WithPopup {
        match layout {
            ComboboxLayout::Trigger { value } => {
                let notices = self.suggestions.model.notices.outlet();
                let trigger = Trigger {
                    field: self,
                    popup: popup.expect("invariant: a trigger has a popup"),
                    anchor: node_ref(),
                    value,
                    placeholder,
                };
                let surface = trigger.surface();
                with_popup(trigger.view(), (surface, notices))
            }
            ComboboxLayout::Inline => self.inline(placeholder),
            ComboboxLayout::Field {
                toggle,
                presentation,
            } => self.with_list(placeholder, Chips::Hidden, toggle, presentation),
            ComboboxLayout::Chips {
                removable,
                presentation,
            } => {
                let chips = if removable {
                    Chips::Removable
                } else {
                    Chips::Fixed
                };
                self.with_list(placeholder, chips, false, presentation)
            }
        }
    }

    fn editor(
        &mut self,
        placeholder: Option<Value<String>>,
        chips: Chips,
        toggle: bool,
        presentation: SelectPresentation,
    ) -> Editor<K> {
        Editor {
            model: self.suggestions.model,
            face: self.suggestions.face.clone(),
            placeholder: placeholder.unwrap_or_else(|| String::new().into_value()),
            input: self.suggestions.input,
            frame: node_ref(),
            chips,
            icon: self.icon.take(),
            clearable: self.clearable,
            toggle,
            presentation,
            in_popup: false,
        }
    }

    /// The field over the list, both in the layout.
    fn inline(mut self, placeholder: Option<Value<String>>) -> WithPopup {
        let popover = SelectPresentation::Popover;
        let editor = self.editor(placeholder, Chips::Hidden, false, popover);
        let list = self.suggestions.surface(None, None);
        let notices = self.suggestions.model.notices.outlet();
        with_popup(column((editor.view(), list)), notices)
    }

    /// The field with its list in a popup or, after a touch, in a sheet.
    fn with_list(
        mut self,
        placeholder: Option<Value<String>>,
        chips: Chips,
        toggle: bool,
        presentation: SelectPresentation,
    ) -> WithPopup {
        let editor = self.editor(placeholder, chips, toggle, presentation);
        let (frame, placeholder) = (editor.frame, editor.placeholder);
        let suggestions = self.suggestions;
        let sheet = (presentation != SelectPresentation::Popover)
            .then(|| suggestions.clone().sheet(placeholder));
        let notices = suggestions.model.notices.outlet();
        let popup = suggestions.popup(frame, self.placement);
        with_popup(editor.view(), (popup, sheet, notices))
    }
}

/// The select-like trigger of a combobox that searches in its popup.
struct Trigger<K: kivact_core::state::ItemKey> {
    field: Field<K>,
    popup: PopupApi,
    anchor: NodeRef,
    value: Option<View>,
    placeholder: Option<Value<String>>,
}

impl<K: kivact_core::state::ItemKey> Trigger<K> {
    /// The popup: the editor over the list. It takes the focus and gives it
    /// back to the trigger.
    fn surface(&self) -> View {
        let popup = self.popup;
        let suggestions = self.field.suggestions.clone();
        let (clearable, placement) = (self.field.clearable, self.field.placement);
        let search_text = message("combobox.placeholder", "Search");
        let anchor = self.anchor;
        popup.initial_focus(suggestions.input).anchor(anchor);
        show(popup.is_open(), move || {
            let editor = Editor {
                model: suggestions.model,
                face: Face {
                    invalid: false.into_value(),
                    semantics: ControlSemantics::default(),
                    ..suggestions.face.clone()
                },
                placeholder: search_text,
                input: suggestions.input,
                frame: node_ref(),
                chips: Chips::Hidden,
                icon: None,
                clearable,
                toggle: false,
                presentation: SelectPresentation::Popover,
                in_popup: true,
            };
            let name = suggestions.face.name;
            let list = suggestions.clone();
            let surface = move || {
                let top = editor.view().into_view();
                list.surface(Some(top), Some(placement.side))
            };
            let overhang = *use_theme()
                .get()
                .ext::<ComboboxTheme>()
                .popup_overhang_value();
            place(anchor, placement, leave_groups(surface), overhang)
                .with_node(|node| node.part(popup.content()))
                .name(name)
        })
        .into_view()
    }

    fn view(self) -> Node {
        let Suggestions { model, face, .. } = self.field.suggestions;
        let (chosen, has_choice) = (model.chosen_text(), model.has_choice());
        let placeholder = self
            .placeholder
            .unwrap_or_else(|| String::new().into_value());
        let shown = memo(move || {
            if has_choice.get() {
                chosen.get()
            } else {
                placeholder.get()
            }
        });
        let value = self
            .value
            .unwrap_or_else(|| text(shown).style(style().single_line()).into_view());
        TriggerFace {
            icon: self.field.icon,
            value,
            value_ref: node_ref(),
            size: face.size,
            placeholder: memo(move || !has_choice.get()),
            invalid: Some(face.invalid),
            searchable: true,
            variants: face.variants,
        }
        .view(
            face.semantics.give_to(node()).node_ref(self.anchor),
            self.popup.trigger(),
        )
    }
}
