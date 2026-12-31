//! Role: The select component, its trigger, option rows and popup surface.

use crate::control_scope::leave_groups;
use crate::control_semantics::{ControlSemantics, either};
use crate::control_size::{ControlSize, default_control_size};
use crate::helpers::placement_over;
use crate::layer::with_recipe_style;
use crate::select::look::{SelectSurfaceState, SelectTheme};
use crate::select::presentation::SelectPresentation;
use crate::select::rows::{OptionContent, OptionRows, custom_content};
use crate::select::scroll_arrow::scroll_arrow;
use crate::select::trigger::TriggerFace;
use kivact_core::custom::{Caller, Part};
use kivact_core::geometry::Edge;
use kivact_core::i18n::message;
use kivact_core::state::{
    Callback, IntoValue, ItemKey, Signal, Value, binding, callback, memo, signal,
};
use kivact_core::style::{ScrollbarWidth, Visibility, style, use_theme};
use kivact_core::view::{
    EditPhase, Element, Handled, IntoView, Node, NodeRef, PopupKind, SurfacePlacement, Variants,
    View, ViewFn, WithPopup, column, for_each, node, node_ref, overlay, scroll, show, text,
    with_popup,
};
use kivact_interaction::{
    IntoSelection, ListItem, ListItemState, PopupState, SelectApi, Selection, use_select,
};
use kivact_macros::component;
use std::rc::Rc;

/// Builds the surface that holds the options after a touch: from the select's
/// name, whether it is shown, the trigger and the list of options.
type SheetFactory = Rc<dyn Fn(Value<String>, Signal<bool>, NodeRef, ViewFn) -> View>;

/// A button that shows the chosen one of `items` and opens the list to choose
/// from.
///
/// `selected` is a `Signal<Option<K>>` for one choice or a `Signal<Vec<K>>`
/// for several: then a press adds or removes an option and the list stays
/// open. The keys and the focus are those of
/// [`use_select`](kivact_interaction::use_select). Name it with `label`, or
/// put it in a [`field`](crate::field), which also marks it invalid or
/// disabled.
///
/// - `placeholder` is shown while nothing is chosen. With `clearable` it is
///   also the first option of a single choice, which takes the choice back.
/// - `size` is the height (by default the size of the group around it).
/// - `icon` is drawn before the text; `value` replaces the text, for a trigger
///   that shows more than the label (the options stay named by their labels).
/// - `item` replaces what an option shows, its check included. It is built once
///   per option from its item and its state, both reactive.
/// - Options given a [`ListItem::with_group`] are listed under headings;
///   `separators` draws a line between the groups.
/// - `placement` is the side of the trigger the list opens on. `item_aligned`
///   lays the list over the trigger instead, with the chosen option on the
///   trigger's text. The theme decides when neither is given
///   ([`SelectTheme::item_aligned`]).
/// - `keep_width` makes the trigger as wide as its widest option, so a choice
///   does not resize it.
/// - `open` is the caller's own open state; `open_on_arrow` opens the list on
///   an arrow key instead of changing the choice; `keep_trigger_focus` (on by
///   default) leaves the focus on the trigger while the list is open.
/// - `presentation` moves the options to a bottom sheet after a touch, and
///   `sheet` builds that surface.
/// - `on_edit` observes each choice and `on_active_change` the option being
///   tried out while the list is open.
///
/// ```no_run
/// use kivact::prelude::*;
///
/// fn food() -> impl IntoView {
///     let chosen = signal(None::<&str>);
///     let options = vec![
///         ListItem::new("apple", "Apple").with_group("Fruits"),
///         ListItem::new("pear", "Pear").with_group("Fruits"),
///         ListItem::new("leek", "Leek").with_group("Vegetables"),
///     ];
///     select(options, chosen)
///         .label("Food")
///         .placeholder("Choose a food")
///         .separators(true)
/// }
/// ```
///
/// ```no_run
/// use kivact::prelude::*;
///
/// fn marked() -> impl IntoView {
///     let chosen = signal(Vec::<&str>::new());
///     let options = vec![ListItem::new("apple", "Apple"), ListItem::new("pear", "Pear")];
///     select(options, chosen)
///         .label("Fruits")
///         .value(text(move || format!("{} chosen", chosen.with(Vec::len))))
///         .item(|item, state| {
///             text(move || {
///                 let mark = if state.get().selected { "* " } else { "" };
///                 format!("{mark}{}", item.get().label())
///             })
///         })
/// }
/// ```
#[component]
pub fn select<K: ItemKey, S: IntoSelection<K>>(
    items: Value<Vec<ListItem<K>>>,
    selected: S,
    label: Option<Value<String>>,
    placeholder: Option<Value<String>>,
    clearable: Option<Value<bool>>,
    size: Option<Value<ControlSize>>,
    icon: Option<View>,
    value: Option<View>,
    item: Option<Rc<dyn Fn(Value<ListItem<K>>, Value<ListItemState>) -> View>>,
    #[prop(default = false)] separators: bool,
    placement: Option<SurfacePlacement>,
    item_aligned: Option<bool>,
    #[prop(default = false)] keep_width: bool,
    open: Option<Signal<bool>>,
    #[prop(default = false)] open_on_arrow: Value<bool>,
    #[prop(default = true)] keep_trigger_focus: Value<bool>,
    #[prop(default = SelectPresentation::Popover)] presentation: SelectPresentation,
    sheet: Option<Rc<dyn Fn(Value<String>, Signal<bool>, NodeRef, ViewFn) -> View>>,
    on_edit: Option<Callback<EditPhase>>,
    on_active_change: Option<Callback<Option<K>>>,
    #[caller] caller: Caller,
) -> impl Element {
    let variants = caller.variants();
    let semantics = ControlSemantics::of(&caller, label).beside_caller("select", &caller);
    let size = size.unwrap_or_else(|| default_control_size().into_value());
    let theme = use_theme().get().ext::<SelectTheme>();
    let over_trigger =
        item_aligned.unwrap_or_else(|| placement.is_none() && *theme.item_aligned_value());
    let theme = *theme.placement_value();
    let face = Face {
        variants,
        disabled: either(caller.disabled(), semantics.disabled),
        invalid: caller.invalid().or(semantics.invalid),
        semantics,
        placeholder,
        size,
        icon,
        value,
        separators,
        placement: placement_over(placement, theme),
        over_trigger,
        keep_width,
        open: open.unwrap_or_else(|| signal(false)),
        open_on_arrow,
        keep_trigger_focus,
        presentation,
        sheet: sheet.unwrap_or_else(|| Rc::new(bottom_drawer)),
        on_edit,
    };
    let content = item.map(custom_content);
    match (selected.into_selection(), clearable) {
        (Selection::Single(selected), Some(clearable)) => {
            with_none(items, selected, clearable, content, on_active_change, &face).view(face)
        }
        (selected, _) => Choices {
            items,
            selected,
            content,
            on_active_change,
            is_none: |_| false,
        }
        .view(face),
    }
}

/// The options of a select and what is chosen among them.
struct Choices<K: ItemKey> {
    items: Value<Vec<ListItem<K>>>,
    selected: Selection<K>,
    content: Option<OptionContent<K>>,
    on_active_change: Option<Callback<Option<K>>>,
    /// Whether a key is the option that stands for no choice.
    is_none: fn(&K) -> bool,
}

/// The choice among `items` and, before them while `clearable` is on, the placeholder as an option
/// that stands for no choice.
fn with_none<K: ItemKey>(
    items: Value<Vec<ListItem<K>>>,
    selected: Signal<Option<K>>,
    clearable: Value<bool>,
    content: Option<OptionContent<K>>,
    on_active_change: Option<Callback<Option<K>>>,
    face: &Face,
) -> Choices<Option<K>> {
    let none = face
        .placeholder
        .unwrap_or_else(|| message("select.placeholder", "Select…"));
    let rows = memo(move || {
        let some = items.get().into_iter().map(|item| {
            let key = item.key().clone();
            item.with_key(Some(key))
        });
        (clearable.get().then(|| ListItem::new(None, none)))
            .into_iter()
            .chain(some)
            .collect()
    });
    Choices {
        items: rows,
        selected: Selection::Single(binding(
            move || Some(selected.get()),
            move |key| selected.set(key.flatten()),
        )),
        content: content.map(|content| -> OptionContent<Option<K>> {
            Rc::new(move |item, state| {
                let key = item.with_untracked(|item| item.key().clone())?;
                content(memo(move || item.get().with_key(key.clone())), state)
            })
        }),
        on_active_change: on_active_change
            .map(|preview| callback(move |key: Option<Option<K>>| preview.try_call(key.flatten()))),
        is_none: Option::is_none,
    }
}

/// What the caller asked of a select besides its options.
struct Face {
    /// What the trigger is marked with besides the caller's own modifiers.
    semantics: ControlSemantics,
    variants: Variants,
    disabled: Option<Value<bool>>,
    invalid: Option<Value<bool>>,
    placeholder: Option<Value<String>>,
    size: Value<ControlSize>,
    icon: Option<View>,
    value: Option<View>,
    separators: bool,
    placement: SurfacePlacement,
    over_trigger: bool,
    keep_width: bool,
    open: Signal<bool>,
    open_on_arrow: Value<bool>,
    keep_trigger_focus: Value<bool>,
    presentation: SelectPresentation,
    sheet: SheetFactory,
    on_edit: Option<Callback<EditPhase>>,
}

impl<K: ItemKey> Choices<K> {
    /// The trigger, its popup and its touch sheet.
    fn view(self, face: Face) -> WithPopup {
        let mut behavior = use_select(self.items, self.selected, face.open)
            .open_on_arrow(face.open_on_arrow)
            .keep_trigger_focus(face.keep_trigger_focus);
        if let Some(on_edit) = face.on_edit {
            behavior = behavior.on_edit(move |phase| on_edit.call(phase));
        }
        if let Some(placeholder) = face.placeholder {
            behavior = behavior.placeholder(placeholder);
        }
        if let Some(preview) = self.on_active_change {
            behavior = behavior.on_active_change(move |key| preview.try_call(key));
        }
        let (selected, is_none) = (self.selected, self.is_none);
        let unknown = behavior.is_placeholder();
        let parts = Parts {
            behavior,
            items: self.items,
            size: face.size,
            name: face.semantics.text(),
            variants: face.variants,
            anchor: node_ref(),
            line_up: LineUp {
                value: node_ref(),
                option: node_ref(),
            },
            placeholder: face.placeholder,
            unchosen: memo(move || {
                unknown.get()
                    || match selected {
                        Selection::Single(key) => key.with(|key| key.as_ref().is_some_and(is_none)),
                        Selection::Multiple(_) => false,
                    }
            }),
            item: self.content,
            separators: face.separators,
        };
        let trigger = parts.trigger_part(face.disabled, face.presentation);
        let control = parts.trigger(
            face.semantics.give_to(node()),
            trigger,
            face.icon,
            face.value,
            face.keep_width,
            face.invalid,
        );
        let popup = parts.popup(face.placement, face.over_trigger);
        let sheet = (face.presentation != SelectPresentation::Popover)
            .then(|| parts.sheet(face.open, face.sheet));
        with_popup(control, (popup, sheet))
    }
}

/// The nodes an item-aligned list lines up: the trigger's text and the text of
/// the option chosen when the list opened.
#[derive(Clone, Copy)]
struct LineUp {
    value: NodeRef,
    option: NodeRef,
}

/// What the trigger, the popup and the sheet of one select are built from.
#[derive(Clone)]
struct Parts<K: ItemKey> {
    behavior: SelectApi<K>,
    items: Value<Vec<ListItem<K>>>,
    size: Value<ControlSize>,
    name: Value<String>,
    variants: Variants,
    anchor: NodeRef,
    line_up: LineUp,
    placeholder: Option<Value<String>>,
    /// Whether the trigger shows the placeholder.
    unchosen: Value<bool>,
    item: Option<OptionContent<K>>,
    separators: bool,
}

impl<K: ItemKey> Parts<K> {
    /// The trigger's behavior. A presentation with a sheet opens it after a
    /// completed touch; the mouse and the keyboard always open the popup.
    fn trigger_part(
        &self,
        disabled: Option<Value<bool>>,
        presentation: SelectPresentation,
    ) -> Part<PopupState> {
        let behavior = self.behavior;
        if presentation == SelectPresentation::Popover {
            return behavior.trigger();
        }
        let shown = behavior.is_open();
        let in_sheet = behavior.is_sheet_open();
        let tap = kivact_interaction::use_sheet_tap(move || {
            !shown.get() && !disabled.is_some_and(|disabled| disabled.get())
        });
        let trigger =
            behavior.trigger_with_sheet(move || tap.take_tap() && presentation.uses_sheet());
        Part::new(trigger.state(), move |host| {
            host.part(trigger)
                .part(tap.target())
                .on_pointer(move |event| {
                    tap.pointer(event);
                    Handled::No
                })
                .has_popup(move || {
                    Some(if in_sheet.get() {
                        PopupKind::Dialog
                    } else {
                        PopupKind::ListBox
                    })
                })
        })
    }

    /// The trigger: the caller's icon, the chosen label (or the caller's
    /// `value`) and the theme's `chevron-down`.
    fn trigger(
        &self,
        root: Node,
        part: Part<PopupState>,
        icon: Option<View>,
        value: Option<View>,
        keep_width: bool,
        invalid: Option<Value<bool>>,
    ) -> Node {
        let shown = value.unwrap_or_else(|| {
            text(self.behavior.label())
                .style(style().single_line())
                .into_view()
        });
        let widest = keep_width.then(|| self.widths());
        TriggerFace {
            icon,
            value: (shown, widest).into_view(),
            value_ref: self.line_up.value,
            size: self.size,
            placeholder: self.unchosen,
            invalid,
            searchable: false,
            variants: self.variants.clone(),
        }
        .view(root.node_ref(self.anchor), part)
    }

    /// Every option's label and the placeholder at no height, so that the box
    /// holding them is as wide as the widest.
    fn widths(&self) -> Node {
        let labels = for_each(
            self.items,
            |item| item.key().clone(),
            |item| text(move || item.with(ListItem::label)).style(style().single_line()),
        );
        column((
            self.placeholder
                .map(|text_value| text(text_value).style(style().single_line())),
            labels,
        ))
        .style(style().height(0).visibility(Visibility::Hidden))
    }

    /// The options, in the popup or in the touch sheet.
    fn options(&self, sheet: bool) -> View {
        let behavior = self.behavior;
        let option_text = self.line_up.option;
        // The list lines up with the option that is chosen when it opens; it
        // stays put while several are chosen in it.
        let aligned = (!sheet).then(|| behavior.initial_option()).flatten();
        OptionRows {
            items: self.items,
            content: self.item.clone(),
            separators: self.separators,
            variants: self.variants.clone(),
            sheet: sheet.then_some(self.size),
        }
        .view(
            move |key| {
                if sheet {
                    behavior.sheet_item(key)
                } else {
                    behavior.item(key)
                }
            },
            move |key| (aligned.as_ref() == Some(key)).then_some(option_text),
        )
    }

    /// The floating list, mounted while the select is open outside its sheet.
    fn popup(&self, placement: SurfacePlacement, over_trigger: bool) -> View {
        let parts = self.clone();
        let (shown, in_sheet) = (self.behavior.is_open(), self.behavior.is_sheet_open());
        show(
            move || shown.get() && !in_sheet.get(),
            move || {
                let part = parts.behavior.content();
                let state = part.state();
                let arrows = *use_theme().get().ext::<SelectTheme>().scroll_arrows_value();
                let rows = scroll(column(parts.options(false)));
                let rows = if arrows {
                    let list = node_ref();
                    let arrow = |edge| scroll_arrow(list, edge, parts.variants.clone());
                    let rows = rows
                        .node_ref(list)
                        .style(style().min_height(0).scrollbar_width(ScrollbarWidth::None));
                    column((rows, arrow(Edge::Top), arrow(Edge::Bottom)))
                } else {
                    column(rows.style(style().min_height(0)))
                };
                // It shrinks with the space the window leaves for the popup.
                let list = with_recipe_style(
                    rows.style(style().min_height(0)),
                    |r: &SelectTheme| r.surface_recipe(),
                    &parts.variants,
                    move || SelectSurfaceState {
                        open: state.get().open,
                        item_aligned: over_trigger,
                        side: placement.side,
                    },
                );
                let layer = overlay(parts.anchor, placement.side, leave_groups(move || list))
                    .with_node(|node| node.part(part))
                    .name(parts.name)
                    .placed(placement)
                    .at_least_anchor_width();
                if over_trigger {
                    layer.line_up(parts.line_up.option, parts.line_up.value)
                } else {
                    layer
                }
            },
        )
        .into_view()
    }

    /// The options in the surface `factory` builds, shown after a touch.
    fn sheet(&self, open: Signal<bool>, factory: SheetFactory) -> View {
        let (shown, in_sheet) = (self.behavior.is_open(), self.behavior.is_sheet_open());
        let visible = binding(
            move || shown.get() && in_sheet.get(),
            move |show| {
                if !show {
                    open.set(false);
                }
            },
        );
        let parts = self.clone();
        factory(
            self.name,
            visible,
            self.anchor,
            ViewFn::from(move |()| {
                column(parts.options(true))
                    .part(parts.behavior.sheet_content())
                    .name(parts.name)
            }),
        )
    }
}

/// The standard touch surface: a drawer from the bottom edge.
fn bottom_drawer(label: Value<String>, open: Signal<bool>, _: NodeRef, content: ViewFn) -> View {
    crate::dialog(label, open)
        .kind(crate::dialog::DialogKind::Drawer(
            kivact_core::geometry::Edge::Bottom,
        ))
        .drag_handle(true)
        .content(move || content.call(()))
        .into_view()
}
