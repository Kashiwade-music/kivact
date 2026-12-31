//! Role: A select attaches a combo box trigger and its list box to caller nodes.
//!
//! Unstyled behavior and semantics of a select: a combo box that opens a
//! list box of keyed options.
//!
//! The closed trigger and the open list are two [`ListApi`]s over
//! the same options with the listbox policy, and the open list types into
//! the closed trigger's type-to-find prefix, so a letter typed at the trigger
//! and one typed in the list continue the same search. The closed trigger can select
//! options that are not mounted; there is no public raw input dispatch for
//! it. Choosing uses the list's private mounted selection path, and the
//! focus after closing is the popup's (see `crate::popup`). Row count, scroll
//! height and the selected mark are the caller's look; the standard
//! `kivact::ui::select` makes its list at least as wide as the trigger
//! (`at_least_anchor_width`).

use super::machine;

use crate::Selection;
use crate::list::use_list_retaining;
use crate::options_cell::OptionsCell;
use kivact_core::custom::{Part, part};
use kivact_core::state::{MachineHandle, binding, machine};
use kivact_core::view::HandlerResult;

use crate::{
    ListApi, ListGesture, ListItem, ListItemState, ListOptions, PopupApi, PopupCloseReason,
    PopupState, use_list, use_popup,
};
use kivact_core::i18n::message;
use kivact_core::state::{
    Callback, Signal, Value, Var, effect, memo, on_cleanup, on_mount, signal, var,
};
use kivact_core::state::{IntoText, IntoValue, callback};
use kivact_core::view::{
    Element, Handled, IntoView, Key, KeyEvent, PointerEvent, PointerPhase, Role,
};

#[derive(Clone, Copy)]
struct SelectOptions {
    arrow_open: Value<bool>,
    keep_trigger_focus: Value<bool>,
}

// xtask-allow(state): independent: open is the caller's binding, written by the caller, by open_with (show, show_sheet, trigger and the arrow keys), by the sheet's choice and by the popup's close (hide, dismissal); session is the machine that follows open one way (only the feed of open sends Opened and Closed) and holds the opening's surface, highlight, hovered and previewed, noted by Prepare (open_with and the sheet's attach) and by Highlight, Hover and Preview; selection is the caller's selection binding, written by the list's and the closed trigger's choice; hovered is the pointer's hover over the sheet's rows, written by track_preview; placeholder is set once by placeholder(); preview is set once by on_active_change
/// A select over keyed [`ListItem`]s, without a look of its own.
///
/// `SelectApi` adds the behavior and semantics of a combo box and its list box
/// to nodes the caller draws: [`trigger`](Self::trigger) is the combo box,
/// [`content`](Self::content) the caller's `overlay(..)` holding the list, and
/// [`item`](Self::item) each row, rendered with `for_each` over the
/// options while [`shown`](Self::is_open) is true. [`label`](Self::label) is what
/// the trigger shows. The selection is the caller's: a `Signal<Option<K>>` for
/// one option or a `Signal<Vec<K>>` for several; the select holds no state
/// besides whether the list is open. A selected key that is not among the
/// options (filtered out, not loaded yet) stays selected, and the trigger
/// shows the placeholder until the option returns.
///
/// With several options a choice adds or removes its option and the list stays
/// open, and the keys that select at a closed trigger open the list instead,
/// on the option they would select.
///
/// Keys at the closed trigger: Up and Down select the previous and next
/// enabled option and stop at the ends, Home and End select the first and the
/// last, and a letter key selects the next enabled option whose label starts
/// with it (letters typed within 500 ms of each other are matched together),
/// all without opening the list. Alt+Down, Alt+Up, F4, Enter, Space, a click
/// and an assistive technology's Activate or Expand open it; a click or Escape
/// closes it again.
///
/// The open list highlights the selected option, or else the first enabled
/// one, while physical focus stays on the trigger. Up, Down, Home, End and
/// letter keys move the active option only; Enter,
/// Space and a click choose the focused option, close the list and give the
/// focus back to the trigger. Escape and Alt+Up close it without choosing, and
/// so does Tab, which moves the focus on from the list as usual. The focused
/// option is scrolled into view; how many rows show before the list scrolls
/// is the caller's layout. Disabled options are skipped by every key and
/// cannot be chosen. If the binding rejects or fails the write, the error is
/// reported and the list closes as for any choice.
///
/// Semantics: the trigger is a `Role::ComboBox` with the label as its value,
/// `expanded` and `controls` the list; the surface is a `Role::ListBox`, which
/// the caller names like the trigger; each option is a `Role::Option` named by
/// its label, `selected` when it is the selection.
///
/// The placeholder is the message `select.placeholder` (default `Select…`)
/// unless [`placeholder`](Self::placeholder) gives another text.
///
/// [`on_active_change`](Self::on_active_change) lets the application try an option out
/// while the list is open, such as showing a theme before it is chosen.
///
/// ```no_run
/// use kivact::interaction::{ListItem, use_select};
/// use kivact::view::Element;
/// use kivact::prelude::*;
/// use kivact::view::{Placement, overlay};
///
/// fn size_picker(size: Signal<Option<&'static str>>) -> impl IntoView {
///     let options = vec![
///         ListItem::new("s", "Small"),
///         ListItem::new("m", "Medium"),
///         ListItem::new("l", "Large").disabled(true),
///     ];
///     let sizes = use_select(options.clone(), size, signal(false));
///     let trigger = sizes.trigger();
///     let anchor = node_ref();
///     (
///         node().node_ref(anchor).part(trigger).name("Size").child(text(sizes.label())),
///         show(sizes.is_open(), move || {
///             let rows = for_each(options.clone(), |o| *o.key(), move |o| {
///                 let key = o.with(|o| *o.key());
///                 node()
///                     .part(sizes.item(key))
///                     .child(text(move || o.with(|o| o.label())))
///             });
///             overlay(anchor, Placement::Below, column(rows))
///                 .with_node(|node| node.part(sizes.content()))
///                 .name("Size")
///         }),
///     )
/// }
/// ```
pub struct SelectApi<K: kivact_core::state::ItemKey> {
    options: Value<Vec<ListItem<K>>>,
    selection: Selection<K>,
    edit: crate::EditSession<()>,
    /// What the trigger shows while nothing is selected; read tracked.
    placeholder: Signal<Value<String>>,
    /// Reports the option being tried out; read when the surface binds.
    preview: Var<Option<Callback<Option<K>>>>,
    popup: PopupApi,
    /// The caller's open state, which the popup and the machine both follow.
    open: kivact_core::state::Signal<bool>,
    /// Moves the selection while the list is closed.
    closed: ListApi<K>,
    settings: OptionsCell<SelectOptions>,
    session: MachineHandle<machine::Machine<K>>,
    /// The open list's options.
    list: ListApi<K>,
    /// The option the pointer rests on, for the preview.
    hovered: Signal<Option<K>>,
}

impl<K: kivact_core::state::ItemKey> Clone for SelectApi<K> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<K: kivact_core::state::ItemKey> Copy for SelectApi<K> {}

/// A select over `items` whose choice is written to `selected`: a
/// `Signal<Option<K>>` or a `Signal<Vec<K>>`. Setup only.
#[track_caller]
pub fn use_select<K: kivact_core::state::ItemKey>(
    items: impl IntoValue<Vec<ListItem<K>>>,
    selected: impl crate::IntoSelection<K>,
    open: kivact_core::state::Signal<bool>,
) -> SelectApi<K> {
    let options = items.into_value();
    let edit = crate::EditSession::new(|(): ()| {});
    let selection = selected.into_selection().with_edit(edit);
    let preview: Var<Option<kivact_core::state::Callback<Option<K>>>> = var(None);
    let session = machine(
        if open.get_untracked() {
            machine::State::open_with(machine::Opening::default())
        } else {
            machine::State::closed()
        },
        || machine::Machine::<K>::new(),
        move |_, effect| match effect {
            machine::Effect::Preview(key) => {
                if let Some(callback) = preview.get() {
                    callback.call(key);
                }
            }
        },
    );
    session.feed(open, |shown| {
        if shown {
            machine::Event::Opened
        } else {
            machine::Event::Closed
        }
    });
    let highlight = binding(
        memo(move || {
            session.state().with(|state| match state {
                machine::State::Open { highlight, .. } => highlight.clone(),
                _ => None,
            })
        }),
        move |key| session.send(machine::Event::Highlight(key)),
    );
    let hovered = binding(
        memo(move || {
            session.state().with(|state| match state {
                machine::State::Open { hovered, .. } => hovered.clone(),
                _ => None,
            })
        }),
        move |key| session.send(machine::Event::Hover(key)),
    );
    let settings = OptionsCell::new(SelectOptions {
        arrow_open: false.into_value(),
        keep_trigger_focus: true.into_value(),
    });
    let retained = retained_focus(settings, session);
    let (closed, list) = trigger_and_list(options, selection, retained, highlight);
    SelectApi {
        edit,
        options,
        selection,
        placeholder: signal(message("select.placeholder", "Select…")),
        preview,
        popup: use_popup(open).anchor_starts_focus_range(true),
        open,
        closed,
        settings,
        session,
        list,
        hovered,
    }
}

impl<K: kivact_core::state::ItemKey> SelectApi<K> {
    /// Observe a committed selection edit.
    pub fn on_edit<R: HandlerResult>(
        self,
        f: impl Fn(kivact_core::view::EditPhase) -> R + 'static,
    ) -> Self {
        self.edit.on_edit(f);
        self
    }

    /// Open on a bare arrow instead of changing the closed selection.
    ///
    /// ArrowDown focuses the first enabled option and ArrowUp focuses the last.
    /// The selected value changes only when the user commits an option.
    pub fn open_on_arrow(self, enabled: impl IntoValue<bool>) -> Self {
        self.settings
            .update(|options| options.arrow_open = enabled.into_value());
        self
    }

    /// Keep physical focus on the trigger while the open list highlights options.
    /// The trigger publishes the active mounted option as its active descendant.
    pub fn keep_trigger_focus(mut self, enabled: impl IntoValue<bool>) -> Self {
        let enabled = enabled.into_value();
        self.settings
            .update(|options| options.keep_trigger_focus = enabled);
        self.popup = self.popup.anchor_starts_focus_range(enabled);
        self
    }

    /// What the trigger shows while no option is selected. Setup only.
    #[track_caller]
    pub fn placeholder(self, text: impl IntoText) -> Self {
        let text = text.into_text_value();
        self.placeholder.update(|placeholder| *placeholder = text);
        self
    }

    /// Report the option the user is trying out while the list is open, so the
    /// application can show it before it is chosen.
    ///
    /// `f` receives `Some(key)` for the enabled option that has the focus, or
    /// that the pointer rests on (the pointer wins while it is over a row), and
    /// again each time that option changes. When the list closes it receives
    /// `None`, whether an option was chosen or not; a choice is written to the
    /// selection first. A preview never selects: the selection is still only
    /// what the binding receives. Setup only.
    ///
    /// ```no_run
    /// use kivact::interaction::{ListItem, use_select};
    /// use kivact::prelude::*;
    ///
    /// fn theme_picker(chosen: Signal<Option<&'static str>>, shown: Signal<&'static str>) {
    ///     let options = vec![ListItem::new("dark", "Dark"), ListItem::new("light", "Light")];
    ///     let themes = use_select(options, chosen, signal(false)).on_active_change(move |key| {
    ///         shown.set(key.or(chosen.get_untracked()).unwrap_or("dark"));
    ///     });
    ///     let _ = themes;
    /// }
    /// ```
    pub fn on_active_change<R: HandlerResult>(self, f: impl Fn(Option<K>) -> R + 'static) -> Self {
        let f = callback(f);
        self.preview.set(Some(f));
        self
    }

    /// The label of the selected option (several are joined with commas), or
    /// the placeholder while none is selected or no selected key is among the
    /// options. The caller puts it in the trigger; it is also the trigger's
    /// accessible value. Setup only.
    #[track_caller]
    pub fn label(self) -> Value<String> {
        let placeholder = self.placeholder;
        memo(move || {
            let labels = self.chosen(|row| row.label.get());
            if labels.is_empty() {
                placeholder.with(|text| text.get())
            } else {
                labels.join(", ")
            }
        })
    }

    /// Whether no selected key is among the options, so that the trigger
    /// shows the placeholder. Setup only.
    #[track_caller]
    pub fn is_placeholder(self) -> Value<bool> {
        memo(move || self.chosen(|_| ()).is_empty())
    }

    /// What `read` gives for each selected option, in the selection's order.
    fn chosen<T>(self, read: impl Fn(&ListItem<K>) -> T) -> Vec<T> {
        self.closed.index().with(|index| {
            self.options.with(|rows| {
                let find = |key: &K| index.source(key).and_then(|at| rows.get(at)).map(&read);
                match self.selection {
                    Selection::Single(value) => value
                        .with(|key| key.as_ref().and_then(find))
                        .into_iter()
                        .collect(),
                    Selection::Multiple(values) => {
                        values.with(|keys| keys.iter().filter_map(find).collect())
                    }
                }
            })
        })
    }

    /// Choose the mounted option `key`: a single choice replaces the selection
    /// and closes the list, one of several is added or removed. Returns
    /// whether the option could be chosen.
    fn choose(self, key: K, close: impl Fn()) -> bool {
        match self.selection {
            Selection::Single(_) => {
                let chosen = self.list.select_mounted(key);
                if chosen {
                    close();
                }
                chosen
            }
            Selection::Multiple(_) => self.list.select(key, ListGesture::Toggle),
        }
    }

    /// Whether the list is open. The caller mounts the content while it is
    /// true, and may draw the trigger with it, such as a chevron that flips.
    pub fn is_open(self) -> Value<bool> {
        self.popup.is_open()
    }

    /// Whether the open select is presented in its touch sheet.
    pub fn is_sheet_open(self) -> Value<bool> {
        memo(move || {
            self.session.state().with(|state| {
                matches!(
                    state,
                    machine::State::Open {
                        surface: machine::Surface::Sheet,
                        ..
                    }
                )
            })
        })
    }

    /// Show the options in a touch sheet; an open popover list moves to the
    /// sheet. Nothing changes while the sheet shows. Use
    /// [`Self::trigger_with_sheet`] for a trigger that chooses the surface.
    pub fn show_sheet(self) {
        let in_sheet = self.session.state().with_untracked(|state| {
            matches!(
                state,
                machine::State::Open {
                    surface: machine::Surface::Sheet,
                    ..
                }
            )
        });
        if !in_sheet {
            self.open_with(machine::Opening {
                opened_by: machine::OpenedBy::Pointer,
                surface: machine::Surface::Sheet,
            });
        }
    }

    /// Show the options in the popover. Nothing changes while they show.
    pub fn show(self) {
        if !self.is_open().get_untracked() {
            self.open_with(machine::Opening::default());
        }
    }

    /// Note the details of the next opening, then write the open state. The
    /// machine follows the write; an open list only takes the surface.
    fn open_with(self, opening: machine::Opening) {
        self.session.send(machine::Event::Prepare(opening));
        if !self.open.get_untracked() {
            self.open.set(true);
        }
    }

    /// The list's floating surface with its content, mounted at the trigger
    /// while the list is open, in a fresh owner on every opening.
    #[track_caller]
    pub fn surface<V: kivact_core::view::IntoView>(
        self,
        placement: kivact_core::view::Placement,
        content: impl Fn() -> V + 'static,
    ) -> kivact_core::view::View {
        kivact_core::view::show(self.is_open(), move || {
            kivact_core::view::overlay(self.popup.anchor_ref(), placement, content())
                .with_node(|node| node.part(self.content()))
        })
        .into_view()
    }

    /// Hide the options as [`PopupCloseReason::Programmatic`]. Nothing
    /// changes while they are hidden.
    pub fn hide(self) {
        self.session.send(machine::Event::Closing);
        self.popup.close(PopupCloseReason::Programmatic);
    }

    /// Show hidden options and hide shown ones.
    pub fn toggle(self) {
        if self.is_open().get_untracked() {
            self.hide();
        } else {
            self.show();
        }
    }

    /// The combo box: a focusable `Role::ComboBox` that publishes the label
    /// as its value, `expanded` and the list it `controls`, and opens the
    /// list. Its key and activation handling runs after the caller's own
    /// handlers. The part's `node_ref` is the anchor for the surface's
    /// overlay and where the focus returns. Setup only.
    #[track_caller]
    pub fn trigger(self) -> Part<PopupState> {
        self.trigger_with_sheet(|| false)
    }

    /// Build a trigger whose activation chooses a touch sheet when `choose`
    /// returns true. The chooser runs once per activation, before opening or
    /// closing, and may consume the caller's completed touch gesture.
    /// Mouse and keyboard gestures should make the chooser return false.
    /// Setup only; the chooser is fixed when this part is constructed.
    #[track_caller]
    pub fn trigger_with_sheet(self, choose: impl Fn() -> bool + 'static) -> Part<PopupState> {
        let label = self.label();
        let popup = self.popup;
        let arrow_open = memo(move || {
            self.settings
                .value()
                .with(|options| options.arrow_open.get())
        });
        let retained = memo(move || {
            self.settings
                .value()
                .with(|options| options.keep_trigger_focus.get())
        });
        let base = popup.base_trigger();
        let part_state = base.state();
        Part::new(part_state, move |host| {
            let trigger = host
                .part(base)
                .on_press(move || {
                    let sheet = choose();
                    if self.is_open().get_untracked() {
                        self.hide();
                    } else if sheet {
                        self.show_sheet();
                    } else {
                        self.show();
                    }
                })
                .a11y_action(kivact_core::view::A11yAction::Expand, move |_| {
                    self.open_with(machine::Opening::default())
                })
                .a11y_action(kivact_core::view::A11yAction::Collapse, move |_| {
                    popup.close(PopupCloseReason::Accessibility)
                })
                .role(Role::ComboBox)
                .value_text(label)
                .on_key(move |event| self.trigger_key(&event, retained.get(), arrow_open.get()));
            trigger.active_descendant(move || {
                if retained.get() && popup.is_open().get() {
                    self.list.active_ref()
                } else {
                    None
                }
            })
        })
    }

    /// A key on the trigger: the list's own keys while it is open, else the
    /// keys that open it or change the choice of a closed one.
    fn trigger_key(self, event: &KeyEvent, retained: bool, arrow_open: bool) -> Handled {
        let m = event.modifiers();
        let arrow = matches!(event.key(), Key::ArrowDown | Key::ArrowUp);
        if self.popup.is_open().get() {
            // The focus is back on the trigger while the list is open
            // (Shift+Tab, or a click on it): the list's keys apply.
            return if event.key() == Key::Escape || is_alt_up(event) {
                self.popup.close(PopupCloseReason::Escape);
                Handled::Yes
            } else if retained {
                self.retained_key(event.clone())
            } else {
                Handled::No
            };
        }
        let alt_arrow = m.alt && !m.ctrl && !m.meta && arrow;
        let f4 = event.key() == Key::F(4) && !m.ctrl && !m.alt && !m.meta;
        if alt_arrow || f4 {
            self.open_with(machine::Opening::default());
            return Handled::Yes;
        }
        if m.ctrl || m.alt || m.meta {
            return Handled::No;
        }
        let several = matches!(self.selection, Selection::Multiple(_));
        let opens = match event.key() {
            Key::Home | Key::End => several,
            Key::Char(c) => several && !c.is_control(),
            _ => arrow && !m.shift && (several || arrow_open),
        };
        if opens {
            self.open_with(machine::Opening {
                opened_by: machine::OpenedBy::Key(event.key()),
                surface: machine::Surface::Popover,
            });
            return Handled::Yes;
        }
        if several {
            Handled::No
        } else {
            self.closed.key_selection(event)
        }
    }

    /// The list's surface, for the caller's `overlay(..)` anchored to the
    /// trigger: a `Role::ListBox` connected to the popup's dismissal.
    ///
    /// On each opening it focuses the option the key that opened it asks for, or
    /// else the (first) selected one, or else the first enabled one, and starts
    /// the preview, which ends with the surface.
    /// Escape and Alt+Up close the list, and so does the release of Tab. The
    /// name and placement stay the caller's. Setup only.
    #[track_caller]
    pub fn content(self) -> Part<PopupState> {
        self.content_in(false)
    }

    /// The listbox inside a modal surface that handles its own dismissal.
    /// Its options take physical focus and are rendered with [`Self::sheet_item`].
    #[track_caller]
    pub fn sheet_content(self) -> Part<PopupState> {
        self.content_in(true)
    }

    fn focus_initial_option(self) {
        let Self {
            session,
            options,
            list,
            ..
        } = self;
        let edge = session.state().with_untracked(|state| match state {
            machine::State::Open {
                opened_by: machine::OpenedBy::Key(key),
                ..
            } => Some(*key),
            _ => None,
        });
        if let Some(Key::Char(c)) = edge {
            if list.find_typed(c) {
                return;
            }
        } else if let Some(edge) = edge {
            let key = options.with(|options| {
                let mut enabled = options.iter().filter(|option| !option.disabled);
                let option = if matches!(edge, Key::ArrowUp | Key::End) {
                    enabled.next_back()
                } else {
                    enabled.next()
                };
                option.map(|option| option.key.clone())
            });
            if let Some(key) = key {
                list.focus(key);
            }
            return;
        }
        if self.initial_option().is_some_and(|key| list.focus(key)) {
            return;
        }
        if let Some(key) = self.first_enabled() {
            list.focus(key);
        }
    }

    /// The option an opening list starts from: the first selected one, or else
    /// the first enabled one. Read untracked.
    pub fn initial_option(self) -> Option<K> {
        self.closed
            .index()
            .with_untracked(|index| match self.selection {
                Selection::Single(value) => value
                    .with_untracked(|key| key.clone().filter(|key| index.source(key).is_some())),
                Selection::Multiple(values) => values.with_untracked(|keys| {
                    let known = keys
                        .iter()
                        .filter_map(|key| Some((index.source(key)?, key)));
                    known.min_by_key(|(at, _)| *at).map(|(_, key)| key.clone())
                }),
            })
            .or_else(|| self.first_enabled())
    }

    fn first_enabled(self) -> Option<K> {
        self.options.with_untracked(|options| {
            options
                .iter()
                .find(|option| !option.disabled)
                .map(|option| option.key.clone())
        })
    }

    fn content_in(self, sheet: bool) -> Part<PopupState> {
        let SelectApi {
            preview,
            popup,
            list,
            hovered,
            session,
            ..
        } = self;
        let keep_trigger_focus = if sheet {
            false.into_value()
        } else {
            memo(move || {
                self.settings
                    .value()
                    .with(|options| options.keep_trigger_focus.get())
            })
        };
        let shown = popup.is_open();
        let base = if sheet {
            let input = part(move |input| PopupState {
                input,
                open: shown.get(),
            });
            Part::new(input.state(), move |host| {
                host.part(input).node_ref(popup.content_ref())
            })
        } else {
            popup.content()
        };
        let part_state = base.state();
        Part::new(part_state, move |host| {
            let content = host.part(base);
            let content = content
                .role(Role::ListBox)
                .multiselectable(matches!(self.selection, Selection::Multiple(_)))
                .on_key(move |event: KeyEvent| {
                    if !sheet && (event.key() == Key::Escape || is_alt_up(&event)) {
                        popup.close(PopupCloseReason::Escape);
                        return Handled::Yes;
                    }
                    Handled::No
                })
                // The host consumes Tab to move focus, so the list sees only its
                // release, aimed at the option that has the focus now.
                .on_key_up(move |event: KeyEvent| {
                    if !sheet && event.key() == Key::Tab {
                        popup.close(PopupCloseReason::Tab);
                        Handled::Yes
                    } else {
                        Handled::No
                    }
                })
                .on_attach(move |_| {
                    if sheet {
                        session.send(machine::Event::Prepare(machine::Opening {
                            opened_by: machine::OpenedBy::Pointer,
                            surface: machine::Surface::Sheet,
                        }));
                    }
                    if preview.get().is_some() {
                        track_preview(list, hovered, session);
                    }
                    if keep_trigger_focus.get() {
                        on_cleanup(move || list.reset_highlight());
                    }
                    let anchor = popup.anchor_ref();
                    let anchor_focused = anchor.focused();
                    on_mount(move || {
                        if keep_trigger_focus.get() && !anchor_focused.get() {
                            anchor.restore_focus();
                        }
                        self.focus_initial_option();
                    });
                });
            if keep_trigger_focus.get() {
                content.focus_on_press(popup.anchor_ref())
            } else {
                content
            }
        })
    }

    /// The option `key` of the open list: a `Role::Option` named by its
    /// label and `selected` when it is the selection. Activation chooses it
    /// and closes a list of single choice; the focused option is scrolled
    /// into view. Setup only, in the option's row.
    #[track_caller]
    pub fn item(self, key: K) -> Part<ListItemState> {
        self.item_in(key, false)
    }

    /// An option in the modal listbox; a single choice closes that surface.
    #[track_caller]
    pub fn sheet_item(self, key: K) -> Part<ListItemState> {
        self.item_in(key, true)
    }

    fn item_in(self, key: K, sheet: bool) -> Part<ListItemState> {
        let SelectApi {
            popup,
            open,
            list,
            hovered,
            settings,
            ..
        } = self;
        let keep_trigger_focus = move || {
            !sheet
                && settings
                    .value()
                    .with(|options| options.keep_trigger_focus.get())
        };
        let member = list.base_item(key.clone(), false);
        let active_key = list.active_key();
        let part_state = member.state();
        Part::new(part_state, move |host| {
            let option_ref = kivact_core::view::node_ref();
            let member = host.part(member).node_ref(option_ref);
            let single = matches!(self.selection, Selection::Single(_));
            let member = if single && keep_trigger_focus() {
                let selected_key = key.clone();
                member.selected(move || active_key.is(&selected_key))
            } else {
                member
            };
            let hover_key = key.clone();
            let invoke_key = key;
            member
                .on_press(move || {
                    self.choose(invoke_key.clone(), || {
                        if sheet {
                            open.set(false);
                        } else {
                            popup.close(PopupCloseReason::Selection);
                        }
                    });
                })
                .on_pointer(move |event: PointerEvent| {
                    match event.phase() {
                        PointerPhase::Enter | PointerPhase::Move => {
                            if keep_trigger_focus() {
                                list.highlight_mounted(hover_key.clone());
                            } else {
                                hovered.set(Some(hover_key.clone()));
                            }
                        }
                        PointerPhase::Leave
                            if hovered.get_untracked().as_ref() == Some(&hover_key) =>
                        {
                            hovered.set(None);
                        }
                        _ => {}
                    }
                    Handled::No
                })
                .on_attach(move |_| {
                    let focused = option_ref.focused();
                    effect(move || {
                        if focused.get() {
                            option_ref.scroll_into_view();
                        }
                    });
                })
        })
    }

    /// The open list's keys while the focus stays on the trigger.
    fn retained_key(self, event: KeyEvent) -> Handled {
        let Self { list, popup, .. } = self;
        let modifiers = event.modifiers();
        if modifiers.ctrl || modifiers.alt || modifiers.meta {
            return Handled::No;
        }
        let active = list.active().get();
        let command = match event.key() {
            Key::Enter | Key::Space if !modifiers.shift => {
                // Consume even an empty list or a repeat. Otherwise the core's
                // default Activate would reach the trigger and toggle the popup.
                if let Some(key) = active.filter(|_| !event.repeat()) {
                    self.choose(key, || popup.close(PopupCloseReason::Selection));
                }
                return Handled::Yes;
            }
            Key::PageUp => Key::Home,
            Key::PageDown => Key::End,
            key => key,
        };
        match command {
            Key::ArrowDown | Key::ArrowUp | Key::Home | Key::End => {
                if let Some(key) = active {
                    list.route_focused_key(&key, event, Some(command));
                }
                Handled::Yes
            }
            Key::Char(_) => active.map_or(Handled::No, |key| {
                list.route_focused_key(&key, event, Some(command))
            }),
            _ => Handled::No,
        }
    }
}

fn is_alt_up(event: &KeyEvent) -> bool {
    let m = event.modifiers();
    event.key() == Key::ArrowUp && m.alt && !m.ctrl && !m.meta
}

/// Whether the open list leaves the focus on the trigger: the trigger keeps
/// it, except in the sheet, whose options take the focus.
fn retained_focus<K: kivact_core::state::ItemKey>(
    settings: OptionsCell<SelectOptions>,
    session: MachineHandle<machine::Machine<K>>,
) -> Value<bool> {
    memo(move || {
        settings
            .value()
            .with(|options| options.keep_trigger_focus.get())
            && !session.state().with(|state| {
                matches!(
                    state,
                    machine::State::Open {
                        surface: machine::Surface::Sheet,
                        ..
                    }
                )
            })
    })
}

/// The closed trigger and the open list over the same options. The list
/// leaves the focus on the trigger while `retained` is true, and continues
/// the closed trigger's type-to-find prefix.
fn trigger_and_list<K: kivact_core::state::ItemKey>(
    options: Value<Vec<ListItem<K>>>,
    selection: Selection<K>,
    retained: Value<bool>,
    highlight: Signal<Option<K>>,
) -> (ListApi<K>, ListApi<K>) {
    // The closed trigger moves the selection through the logical order,
    // including options that are not mounted; the open list continues
    // its type-to-find prefix.
    let closed = use_list(options, selection, ListOptions::listbox());
    let list = use_list_retaining(options, selection, ListOptions::listbox(), retained)
        .typeahead_from(closed)
        .shared_highlight(highlight);
    (closed, list)
}

/// Report the previewed option while the list is open: the row the pointer
/// rests on, else the focused one. The machine holds the last reported key and
/// reports `None` when the list closes. Setup only, under the mounted
/// surface's owner.
/// This is the only sender of machine::Event::Preview.
fn track_preview<K: kivact_core::state::ItemKey>(
    list: ListApi<K>,
    hovered: Signal<Option<K>>,
    session: MachineHandle<machine::Machine<K>>,
) {
    let active = list.active();
    effect(move || {
        let key = hovered.get().or_else(|| active.get());
        session.send(machine::Event::Preview(key));
    });
}
