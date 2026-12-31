//! Role: The frame of a combobox: its chips, its editor and the clear and toggle buttons.

use super::labels::label;
use super::look::{ComboboxChipState, ComboboxFrameState, ComboboxTheme};
use super::setup::{Chips, Face, Model};
use crate::button_group::joined;
use crate::button_group::look::ButtonGroupMemberKind;
use crate::layer::{with_base_recipe_style, with_recipe_style};
use crate::{ButtonVariant, ControlSize, SelectPresentation, button, text_input};
use kivact_core::custom::PartState;
use kivact_core::i18n::{message, message_with};
use kivact_core::state::{ItemKey, Signal, Value, binding, memo};
use kivact_core::view::{
    Element, Handled, IntoView, Key, Node, NodeRef, PointerEvent, PointerKind, PointerPhase, View,
    for_each, icon, row, show, text,
};
use kivact_interaction::{Selection, SheetTapApi, use_sheet_tap};

/// The field in which the user types: in the layout, or at the top of a popup.
pub(super) struct Editor<K: ItemKey> {
    pub(super) model: Model<K>,
    pub(super) face: Face<K>,
    pub(super) placeholder: Value<String>,
    pub(super) input: NodeRef,
    /// Bound to the frame.
    pub(super) frame: NodeRef,
    pub(super) chips: Chips,
    /// Drawn before the text.
    pub(super) icon: Option<View>,
    pub(super) clearable: Value<bool>,
    /// Whether a button opens and closes the list.
    pub(super) toggle: bool,
    /// Where a touch opens the list.
    pub(super) presentation: SelectPresentation,
    /// Whether it stands at the top of the popup.
    pub(super) in_popup: bool,
}

impl<K: ItemKey> Editor<K> {
    /// The frame with everything in it.
    pub(super) fn view(mut self) -> Node {
        let state = self.state();
        let variants = self.face.variants.clone();
        let input = self.input;
        let icon = self.icon.take().map(|icon| {
            with_recipe_style(
                row(icon),
                |r: &ComboboxTheme| r.icon_recipe(),
                &variants,
                PartState::default,
            )
        });
        let chips = (self.chips != Chips::Hidden)
            .then(|| self.chips())
            .flatten();
        let editor = self.editor(state);
        let actions = self.actions();
        let frame = with_base_recipe_style(
            row((icon, chips, editor, actions))
                .node_ref(self.frame)
                .with_node(move |node| node.focus_on_press(input)),
            |r: &ComboboxTheme| r.frame_recipe(),
            &variants,
            move || state.get(),
        );
        joined(frame, &variants, ButtonGroupMemberKind::Field)
    }

    fn state(&self) -> Value<ComboboxFrameState> {
        let within = self.frame.focus_within();
        let Face {
            disabled,
            invalid,
            size,
            ..
        } = self.face;
        let (chips, in_popup, has_icon) = (self.chips, self.in_popup, self.icon.is_some());
        let selection = self.model.selection;
        memo(move || ComboboxFrameState {
            focused: within.get(),
            disabled: disabled.get(),
            invalid: invalid.get(),
            size: size.get(),
            chips: match selection {
                Selection::Multiple(keys) if chips != Chips::Hidden => Some(keys.with(Vec::len)),
                _ => None,
            },
            has_icon,
            in_popup,
        })
    }

    /// The chosen options as chips; the focus goes to the editor when one is
    /// removed.
    fn chips(&self) -> Option<View> {
        let Selection::Multiple(values) = self.model.selection else {
            return None;
        };
        let known = self.model.known;
        let (input, disabled) = (self.input, self.face.disabled);
        let removable = self.chips == Chips::Removable;
        let variants = self.face.variants.clone();
        let chips = for_each(
            values,
            |key| key.clone(),
            move |entry| {
                let key = entry.get_untracked();
                let shown = memo(move || entry.with(|key| label(known, key)));
                let remove = removable.then(|| {
                    let name = message_with("combobox.remove", "Remove {label}", move || {
                        [("label", shown.get())]
                    });
                    with_recipe_style(
                        icon_button(name, "x", disabled, input)
                            .size(ControlSize::ExtraSmall)
                            .focusable(true)
                            .on_press(move || {
                                input.focus();
                                let mut keys = values.get_untracked();
                                keys.retain(|item| item != &key);
                                values.set(keys);
                            }),
                        |r: &ComboboxTheme| r.remove_recipe(),
                        &variants,
                        PartState::default,
                    )
                });
                with_recipe_style(
                    row((text(shown), remove)),
                    |r: &ComboboxTheme| r.chip_recipe(),
                    &variants,
                    move || ComboboxChipState {
                        removable,
                        disabled: disabled.get(),
                    },
                )
            },
        );
        Some(chips.into_view())
    }

    /// The text input with the list's behavior.
    fn editor(&self, state: Value<ComboboxFrameState>) -> View {
        let (list, face) = (self.model.list, &self.face);
        let disabled = face.disabled;
        let shown = list.is_open();
        let tap = use_sheet_tap(move || !disabled.get() && !shown.get());
        let query = list.query();
        let several = matches!(self.model.selection, Selection::Multiple(_));
        with_recipe_style(
            face.semantics
                .give_to(text_input(self.text()).label(face.name))
                .node_ref(self.input)
                .disabled(disabled)
                .invalid(face.invalid)
                .placeholder(self.placeholder)
                .forward_keys(move || {
                    let mut keys = vec![Key::ArrowUp, Key::ArrowDown, Key::Enter, Key::Escape];
                    if several && query.with(String::is_empty) {
                        keys.push(Key::Backspace);
                    }
                    keys
                })
                .with_node(|node| node.part(list.input_for(self.input)))
                .with_node(move |node| node.part(tap.target()))
                .on_pointer(self.open_on_press(tap)),
            |r: &ComboboxTheme| r.input_recipe(),
            &face.variants,
            move || state.get(),
        )
        .into_view()
    }

    /// The text in the editor: what the user types, and otherwise the label of
    /// the single choice.
    fn text(&self) -> Signal<String> {
        let Model {
            list, selection, ..
        } = self.model;
        let (query, filtering) = (list.query(), list.is_filtering());
        let (disabled, chosen) = (self.face.disabled, self.model.chosen_text());
        let typed_only =
            self.face.free_text || self.in_popup || matches!(selection, Selection::Multiple(_));
        binding(
            memo(move || {
                if typed_only || filtering.get() {
                    query.get()
                } else {
                    chosen.get()
                }
            }),
            move |text| {
                if !disabled.get_untracked() {
                    query.set(text);
                }
            },
        )
    }

    /// Open the list from a pointer press, or the sheet from a touch tap.
    fn open_on_press(&self, tap: SheetTapApi) -> impl Fn(PointerEvent) -> Handled + 'static {
        let (list, disabled) = (self.model.list, self.face.disabled);
        let presentation = self.presentation;
        move |event| {
            tap.pointer(event);
            if disabled.get_untracked() {
                return Handled::No;
            }
            let touch = event.kind() == PointerKind::Touch;
            if presentation.uses_sheet() && tap.take_tap() {
                list.show_sheet();
            } else if matches!(event.phase(), PointerPhase::Down(_))
                && !(touch && presentation.uses_sheet())
            {
                list.show();
            }
            Handled::No
        }
    }

    /// The clear button while there is something to clear, or else the button
    /// that opens the list.
    fn actions(&self) -> View {
        let model = self.model;
        let (input, disabled) = (self.input, self.face.disabled);
        let (clearable, has_choice) = (self.clearable, model.has_choice());
        let clearing = memo(move || clearable.get() && has_choice.get());
        let action = |variants| {
            move |button: crate::Button| {
                with_recipe_style(
                    button,
                    |r: &ComboboxTheme| r.action_recipe(),
                    &variants,
                    PartState::default,
                )
            }
        };
        let (clear_look, toggle_look) = (
            action(self.face.variants.clone()),
            action(self.face.variants.clone()),
        );
        let clear = show(clearing, move || {
            clear_look(
                icon_button(message("combobox.clear", "Clear"), "x", disabled, input)
                    .on_press(move || model.clear()),
            )
        });
        let toggle = self.toggle.then(|| {
            show(
                move || !clearing.get(),
                move || {
                    let name = message("combobox.toggle", "Toggle options");
                    toggle_look(
                        icon_button(name, "chevron-down", disabled, input)
                            .on_press(move || model.list.toggle()),
                    )
                },
            )
        });
        (clear, toggle).into_view()
    }
}

/// An icon in a button of its recipe's size that leaves the focus in the editor.
fn icon_button(
    name: Value<String>,
    glyph: &'static str,
    disabled: Value<bool>,
    input: NodeRef,
) -> crate::Button {
    button(name)
        .variant(ButtonVariant::Ghost)
        .size(ControlSize::Medium)
        .hide_label(true)
        .icon(icon(glyph))
        .disabled(disabled)
        .focusable(false)
        .with_node(move |node| node.focus_on_press(input))
}
