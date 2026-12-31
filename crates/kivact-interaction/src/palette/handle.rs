//! Role: A command palette joins a modal dialog and a combobox over commands.
//!
//! Unstyled behavior and semantics of a command palette: a modal with a
//! search field over a filtered, grouped list of commands.
//!
//! [`use_command_palette`] is a Copy handle joining a [`ComboboxApi`] and a
//! modal [`DialogApi`]. Its parts are `content`, `input`, `list`,
//! `group(index)` and `item(key)`, and its state is `visible` (a
//! `Value<Vec<CommandGroup<K>>>`), `active` and `query`; the parts add the
//! input's `controls` and `active_descendant`, the group names and the
//! options' `selected`. [`CommandPaletteApi::surface`] only manages the content's
//! lifetime. A [`Command`] is plain data (key, reactive label, group, hint,
//! keywords, disabled), and the caller draws its icon from the key. The
//! default search is [`filter_commands`] (a substring of the label, group,
//! hint or keywords), replaced with `filter`. A successful run closes the
//! palette and a failed one leaves it open and reports. The shortcut that
//! opens it is the caller's; inside the modal, the closing shortcut goes to
//! `close_on`. The search field, the empty result, the headings, the footer,
//! the scroll height and the look are the caller's drawing.

use crate::Selection;
use crate::collection::Index;
use kivact_core::custom::Prop;
use kivact_core::view::HandlerResult;
use std::rc::Rc;

use crate::{
    ComboboxApi, ComboboxOptions, DialogApi, DialogMode, ListItem, ListItemState, PopupState,
    use_combobox, use_dialog,
};
use kivact_core::UiError;
use kivact_core::custom::{Part, PartState, part};
use kivact_core::i18n::message;
use kivact_core::state::{IntoText, IntoValue, callback};
use kivact_core::state::{Signal, Value, binding, memo, signal};
use kivact_core::style::Icon;
use kivact_core::view::{Element, Handled, IntoView, KeyEvent, Role, View};

/// One command a [`CommandPaletteApi`] lists.
///
/// A command is plain data. The key is the application's identity for it:
/// the palette looks rows up by key, hands the key of the chosen command to
/// its callback and keeps the active row on the same key when the list
/// changes. Keys must be unique in one palette.
///
/// The label, the group and the hint are reactive, so a localized
/// `message(..)` text follows a locale switch, and a command can be built
/// anywhere (a handler, a memo, a test). The keywords are plain text that only
/// the search reads. The [`icon`](Self::icon) is a name in the theme's icon
/// set or an image, which a palette draws at the start of the row.
///
/// ```
/// use kivact::interaction::Command;
/// let commands = vec![
///     Command::new("new", "New file").with_group("File").with_hint("Ctrl N").with_icon("file"),
///     Command::new("open", "Open file").with_group("File").with_keywords(["load"]),
///     Command::new("quit", "Quit").disabled(true),
/// ];
/// assert_eq!(commands.len(), 3);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Command<K> {
    /// The application's identity for the command.
    pub(crate) key: K,
    /// What the row says; also its accessible name.
    pub(crate) label: Prop<String>,
    /// The heading of the run of rows this one belongs to. Rows with no group
    /// have no heading.
    pub(crate) group: Option<Prop<String>>,
    /// Text shown for the command, such as its shortcut.
    pub(crate) hint: Option<Prop<String>>,
    /// Words the search matches that the row does not show.
    pub(crate) keywords: Vec<String>,
    /// The icon drawn at the start of the row.
    pub(crate) icon: Option<Icon>,
    /// A disabled command is skipped by the arrow keys, never active and
    /// never run.
    pub(crate) disabled: bool,
    /// The row carries a check mark: the command's choice is in effect.
    pub(crate) checked: Option<bool>,
}

impl<K> Command<K> {
    /// A command with this key and label.
    pub fn new(key: K, label: impl IntoText) -> Self {
        Self {
            key,
            label: Prop::new(label.into_text()),
            group: None,
            hint: None,
            keywords: Vec::new(),
            icon: None,
            disabled: false,
            checked: None,
        }
    }

    /// Put the command under this heading. Neighbouring commands with the
    /// same group share one heading.
    pub fn with_group(mut self, group: impl IntoText) -> Self {
        self.group = Some(Prop::new(group.into_text()));
        self
    }

    /// Show this text on the row, such as a shortcut.
    pub fn with_hint(mut self, hint: impl IntoText) -> Self {
        self.hint = Some(Prop::new(hint.into_text()));
        self
    }

    /// Words only the search matches.
    pub fn with_keywords(mut self, words: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.keywords = words.into_iter().map(Into::into).collect();
        self
    }

    /// Show `icon` at the start of the row: a name the theme's icon set
    /// resolves (`"file"`) or an image.
    pub fn with_icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Whether the command cannot be chosen.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Make the command a choice that is in effect or not: its row says so, and
    /// shows a check mark while it is.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// The application's identity of the command.
    pub fn key(&self) -> &K {
        &self.key
    }

    /// What the row says, also its accessible name; tracked when read
    /// inside a computation.
    #[track_caller]
    pub fn label(&self) -> String {
        self.label.get()
    }

    /// The heading's current text ([`group`](Self::group)); tracked.
    #[track_caller]
    pub fn group(&self) -> Option<String> {
        self.group.as_ref().map(Prop::get)
    }

    /// The hint's current text ([`hint`](Self::hint)); tracked.
    #[track_caller]
    pub fn hint(&self) -> Option<String> {
        self.hint.as_ref().map(Prop::get)
    }

    /// The words only the search matches ([`keywords`](Self::keywords)).
    pub fn keywords(&self) -> &[String] {
        &self.keywords
    }

    /// The icon given to [`icon`](Self::icon).
    pub fn icon(&self) -> Option<&Icon> {
        self.icon.as_ref()
    }

    /// Whether the command cannot be chosen ([`disabled`](Self::disabled)).
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Whether the command's choice is in effect ([`checked`](Self::checked));
    /// `None` for a command that is no choice.
    pub fn is_checked(&self) -> Option<bool> {
        self.checked
    }
}

/// The default search: the query, trimmed and lowercased, is part of the
/// label, the group, the hint or a keyword, lowercased. An empty query matches
/// everything.
pub fn filter_commands<K>(query: &str, command: &Command<K>) -> bool {
    let query = query.trim().to_lowercase();
    let has = |text: &str| text.to_lowercase().contains(&query);
    has(&command.label.get())
        || command.group.as_ref().is_some_and(|g| has(&g.get()))
        || command.hint.as_ref().is_some_and(|h| has(&h.get()))
        || command.keywords.iter().any(|word| has(word))
}

/// A run of neighbouring shown commands with the same group, which the
/// caller renders below one heading.
#[derive(Clone, Debug, PartialEq)]
pub struct CommandGroup<K> {
    /// The position of the run; key the caller's `for_each` by it (with
    /// whether it has a heading) so its rows stay while the list changes.
    pub index: usize,
    /// The group's heading; `None` for commands with no group.
    pub heading: Option<Prop<String>>,
    /// The commands of the run, in order.
    pub commands: Vec<Command<K>>,
}

type CommandFilter<K> = Rc<dyn Fn(&str, &Command<K>) -> bool>;
type CloseOn = fn(&KeyEvent) -> bool;

/// A search field over a list of commands: a part of the page
/// ([`use_command_list`]), or the content of a [`CommandPaletteApi`], which
/// derefs to it.
///
/// [`input`](Self::input) goes on a caller-owned editing node bound to
/// [`query`](Self::query), [`list`](Self::list) on the node that holds the
/// rows, [`group`](Self::group) on each run of [`visible`](Self::visible)
/// that has a heading, and [`item`](Self::item) on each row. Keys and pointer
/// follow [`ComboboxApi`]: the arrow keys move the active row and wrap at the
/// ends, Home and End move the caret, typing makes the first enabled match
/// active again, and Enter or a click runs a command.
///
/// Semantics: the field is named by the message `palette.search` (`Search
/// commands`), the list is a `Role::ListBox` named `palette.label` (`Command
/// palette`), a group is a `Role::Group` named by its heading, and a row is a
/// `Role::Option` named by its label, `selected` while active.
pub struct CommandListApi<K: kivact_core::state::ItemKey> {
    run: kivact_core::state::Var<kivact_core::state::Callback<K>>,
    combobox: ComboboxApi<K>,
    filter: Signal<CommandFilter<K>>,
    groups: Value<Vec<CommandGroup<K>>>,
}

impl<K: kivact_core::state::ItemKey> Clone for CommandListApi<K> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<K: kivact_core::state::ItemKey> Copy for CommandListApi<K> {}

// xtask-allow(state): independent: open is the caller's binding, written by the caller, by show, hide and toggle, by a successful run's close and by the input's close_on key; close_on is set once by close_on(); the list and the dialog follow open one way, each holding its own opening's state
/// Unstyled behavior and semantics of a command palette, the counterpart of
/// cmdk's `Command.Dialog`.
///
/// The caller owns the open state, through the `Signal<bool>` given to
/// [`use_command_palette`], the commands (a value, so they can change while the
/// palette is open) and a callback that receives the key of the chosen
/// command. The palette holds the query and the active row, both forgotten
/// when it closes. The shortcut that opens it (Ctrl K in most apps) is the
/// application's to bind.
///
/// It joins a modal [`DialogApi`] and a [`CommandListApi`], which it derefs
/// to: [`surface`](Self::surface) mounts the caller's content while it is
/// open, with [`content`](Self::content) on the surface,
/// [`input`](Self::input) on a caller-owned editing node bound to
/// [`query`](CommandListApi::query), [`list`](CommandListApi::list) on the
/// node that holds the rows, [`group`](CommandListApi::group) on each run of
/// [`visible`](CommandListApi::visible) that has a heading, and
/// [`item`](CommandListApi::item) on each row. Running a command and closing stay
/// here, so a kit draws only the look: Enter or a click calls the callback
/// with the key of the active command and closes the palette; if the callback
/// fails the error is reported and the palette stays open.
///
/// When it opens the query is empty, the focus is on the field and the active
/// row is the first enabled one. Keys and pointer follow [`ComboboxApi`]: the
/// arrow keys move the active row and wrap at the ends, Home and End move the
/// caret, typing makes the first enabled match active again. Escape closes it,
/// and so does a key that [`close_on`](Self::close_on) matches. A press inside
/// the surface that does not land on the field leaves the focus on the field.
///
/// Semantics: the surface is a modal `Role::Dialog` named by the message
/// `palette.label` (`Command palette`), the field is named `palette.search`
/// (`Search commands`), the list is a `Role::ListBox` named like the dialog,
/// a group is a `Role::Group` named by its heading, and a row is a
/// `Role::Option` named by its label, `selected` while active.
///
/// ```no_run
/// use kivact::interaction::{Command, use_command_palette};
/// use kivact::view::Element;
/// use kivact::prelude::*;
/// use kivact::view::Placement;
///
/// fn palette(open: Signal<bool>, last: Signal<Option<&'static str>>) -> impl IntoView {
///     let commands = vec![
///         Command::new("save", "Save").with_group("File").with_hint("Ctrl S"),
///         Command::new("theme", "Toggle theme").with_keywords(["dark", "light"]),
///     ];
///     let p = use_command_palette(commands, open).on_activate(move |key| last.set(Some(key)));
///     p.surface(Placement::Center, move || {
///         let rows = for_each(p.visible(), |g| g.index, move |group| {
///             let commands = memo(move || group.with(|g| g.commands.clone()));
///             for_each(commands, |c| *c.key(), move |command| {
///                 let key = command.with(|c| *c.key());
///                 node()
///                     .part(p.item(key))
///                     .child(text(move || command.with(|c| c.label())))
///             })
///         });
///         column((
///             node().name("").part(kivact::interaction::use_text_edit(p.query()).control()).part(p.input()),
///             column(rows).part(p.list()),
///         ))
///     })
/// }
/// ```
pub struct CommandPaletteApi<K: kivact_core::state::ItemKey> {
    open: Signal<bool>,
    commands: CommandListApi<K>,
    dialog: DialogApi,
    close_on: Signal<Option<CloseOn>>,
}

impl<K: kivact_core::state::ItemKey> Clone for CommandPaletteApi<K> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<K: kivact_core::state::ItemKey> Copy for CommandPaletteApi<K> {}

/// The search field and the rows of the palette.
impl<K: kivact_core::state::ItemKey> std::ops::Deref for CommandPaletteApi<K> {
    type Target = CommandListApi<K>;
    fn deref(&self) -> &CommandListApi<K> {
        &self.commands
    }
}

/// A search field over a list of `commands` that is always there, as a part
/// of the page. Setup only.
#[track_caller]
pub fn use_command_list<K: kivact_core::state::ItemKey>(
    commands: impl IntoValue<Vec<Command<K>>>,
) -> CommandListApi<K> {
    command_list(commands.into_value(), signal(true), || ())
}

/// A palette over `commands` shown while `open` is true;
/// [`on_activate`](CommandPaletteApi::on_activate) says what running a
/// command does. Setup only.
#[track_caller]
pub fn use_command_palette<K: kivact_core::state::ItemKey>(
    commands: impl IntoValue<Vec<Command<K>>>,
    open: kivact_core::state::Signal<bool>,
) -> CommandPaletteApi<K> {
    let commands = command_list(commands.into_value(), open, move || open.set(false));
    let input = commands.combobox.input_ref();
    CommandPaletteApi {
        open,
        commands,
        dialog: use_dialog(open, DialogMode::Modal).initial_focus(input),
        close_on: signal(None),
    }
}

/// The search field and the rows over `commands`, shown while `open` is true;
/// `ran` runs after a command that did not fail.
#[track_caller]
fn command_list<K: kivact_core::state::ItemKey>(
    commands: Value<Vec<Command<K>>>,
    open: Signal<bool>,
    ran: impl Fn() + 'static,
) -> CommandListApi<K> {
    let run = kivact_core::state::var(callback(|_: K| ()));
    let filter = signal::<CommandFilter<K>>(Rc::new(filter_commands));
    let index = memo(move || {
        commands.with(|all| {
            Index::new(
                all,
                |command| Some(&command.key),
                |command| !command.disabled,
            )
        })
    });
    let options = memo(move || {
        commands.with(|all| {
            all.iter()
                .map(|command| ListItem {
                    key: command.key.clone(),
                    label: command.label.clone(),
                    disabled: command.disabled,
                    icon: None,
                    pressed_icon: None,
                    description: None,
                    group: None,
                })
                .collect::<Vec<_>>()
        })
    });
    // The list runs the chosen command; it keeps no chosen value. A failing
    // run is reported and leaves a palette open.
    let chosen = binding(
        None::<K>.into_value(),
        move |key: Option<K>| -> Result<(), UiError> {
            if let Some(key) = key {
                run.get().try_call(key)?;
                ran();
            }
            Ok(())
        },
    );
    let query = signal(String::new());
    // `open` opens and closes the inline combobox, which clears the query when
    // it closes.
    let combobox = use_combobox(
        options,
        Selection::Single(chosen),
        query,
        open,
        ComboboxOptions {
            inline: true,
            auto_highlight: true,
        },
    )
    .filter(move |query, option| {
        let at = index.with(|index| index.source(&option.key));
        at.is_some_and(|at| {
            commands.with(|all| {
                all.get(at)
                    .is_some_and(|command| filter.with(|filter| filter(query, command)))
            })
        })
    });
    let visible = combobox.visible();
    let groups = memo(move || command_groups(visible, commands, index));
    CommandListApi {
        run,
        combobox,
        filter,
        groups,
    }
}

impl<K: kivact_core::state::ItemKey> CommandListApi<K> {
    /// Handle activation of a command.
    pub fn on_activate<R: HandlerResult>(self, f: impl Fn(K) -> R + 'static) -> Self {
        self.run.set(callback(f));
        self
    }

    /// Choose which commands the query shows. It receives the query as typed
    /// and a command, and reads the command's reactive texts with `get()`, so
    /// the list follows a locale switch. The default is [`filter_commands`].
    /// Setup only.
    #[track_caller]
    pub fn filter(self, filter: impl Fn(&str, &Command<K>) -> bool + 'static) -> Self {
        let filter: CommandFilter<K> = Rc::new(filter);
        self.filter.update(move |slot| *slot = filter);
        self
    }

    /// The commands the query shows, in runs of neighbouring commands with
    /// the same group, for the caller's `for_each`.
    pub fn visible(self) -> Value<Vec<CommandGroup<K>>> {
        self.groups
    }

    /// The active command, the one Enter runs.
    pub fn active(self) -> Value<Option<K>> {
        self.combobox.active()
    }

    /// The query: bind the field's text to it.
    pub fn query(self) -> Signal<String> {
        self.combobox.query()
    }

    /// The search field, named by the message `palette.search`. Bind its text
    /// to [`query`](Self::query). Setup only.
    #[track_caller]
    pub fn input(self) -> Part<PartState> {
        let base = self.combobox.input();
        let part_state = base.state();
        Part::new(part_state, move |host| {
            host.part(base)
                .name(message("palette.search", "Search commands"))
        })
    }

    /// The list box that holds the rows, named by the message
    /// `palette.label`. Setup only.
    #[track_caller]
    pub fn list(self) -> Part<PartState> {
        let base = self.combobox.content();
        let part_state = base.state();
        Part::new(part_state, move |host| {
            host.part(base)
                .name(message("palette.label", "Command palette"))
        })
    }

    /// The run `index` of [`visible`](Self::visible), which has a heading:
    /// a `Role::Group` named by it. Setup only, in the run's row.
    #[track_caller]
    pub fn group(self, index: usize) -> Part<PartState> {
        let groups = self.groups;
        let input = part(|input| input);
        let part_state = input.state();
        Part::new(part_state, move |host| {
            host.part(input).role(Role::Group).name(move || {
                groups.with(|groups| {
                    groups
                        .get(index)
                        .and_then(|group| group.heading.as_ref())
                        .map(|heading| heading.get())
                        .unwrap_or_default()
                })
            })
        })
    }

    /// The row of the command `key`; see [`ComboboxApi::item`]. Its state's
    /// `active` is whether it is the active command. Setup only.
    #[track_caller]
    pub fn item(self, key: K) -> Part<ListItemState> {
        self.combobox.item(key)
    }
}

impl<K: kivact_core::state::ItemKey> CommandPaletteApi<K> {
    /// Handle activation of a command, which closes the palette unless it
    /// fails.
    pub fn on_activate<R: HandlerResult>(self, f: impl Fn(K) -> R + 'static) -> Self {
        self.commands.on_activate(f);
        self
    }

    /// Choose which commands the query shows; see
    /// [`CommandListApi::filter`]. Setup only.
    #[track_caller]
    pub fn filter(self, filter: impl Fn(&str, &Command<K>) -> bool + 'static) -> Self {
        self.commands.filter(filter);
        self
    }

    /// Whether the palette is open.
    pub fn is_open(self) -> Value<bool> {
        self.open.into_value()
    }

    /// Show the palette unless it is shown.
    pub fn show(self) {
        if !self.open.get_untracked() {
            self.open.set(true);
        }
    }

    /// Hide the palette unless it is hidden.
    pub fn hide(self) {
        if self.open.get_untracked() {
            self.open.set(false);
        }
    }

    /// Show a hidden palette, hide a shown one.
    pub fn toggle(self) {
        self.open.set(!self.open.get_untracked());
    }

    /// A button that opens the palette.
    #[track_caller]
    pub fn trigger(self) -> Part<PopupState> {
        self.dialog.trigger()
    }

    /// The palette's floating surface, for the caller's content: mounted
    /// while the palette is open, anchored at its dialog, in a fresh owner on
    /// every opening.
    #[track_caller]
    pub fn surface<V: IntoView>(
        self,
        placement: kivact_core::view::Placement,
        content: impl Fn() -> V + 'static,
    ) -> View {
        kivact_core::view::show(self.is_open(), move || {
            kivact_core::view::overlay(self.dialog.anchor_ref(), placement, content())
                .with_node(|n| n.part(self.content()))
        })
        .into_view()
    }

    /// Close the palette on a key that `matches`, the same way Escape does.
    ///
    /// A modal keeps the keys to itself, so the application's own shortcut
    /// (Ctrl K, say) cannot reach it while the palette is open. Give the
    /// shortcut that opens it here and it toggles, as cmdk's does. The
    /// function sees every key pressed in the field. Setup only.
    #[track_caller]
    pub fn close_on(self, matches: fn(&KeyEvent) -> bool) -> Self {
        self.close_on.set(Some(matches));
        self
    }

    /// The modal surface, for the caller's centered `overlay(..)`: a
    /// `Role::Dialog` named by the message `palette.label`. Setup only.
    #[track_caller]
    pub fn content(self) -> Part<PopupState> {
        let base = self.dialog.content();
        let part_state = base.state();
        Part::new(part_state, move |host| {
            host.part(base)
                .name(message("palette.label", "Command palette"))
                .focus_on_press(self.commands.combobox.input_ref())
        })
    }

    /// A button that closes the dialog. Setup only.
    #[track_caller]
    pub fn close_trigger(self) -> Part<PopupState> {
        self.dialog.close_trigger()
    }

    /// The search field as [`CommandListApi::input`], with
    /// [`close_on`](Self::close_on) before its keys. Setup only.
    #[track_caller]
    pub fn input(self) -> Part<PartState> {
        let close_on = self.close_on;
        let open = self.open;
        let base = self.commands.input();
        let part_state = base.state();
        Part::new(part_state, move |host| {
            host.part(base).on_key(move |event: KeyEvent| {
                if close_on.get().is_some_and(|matches| matches(&event)) {
                    open.set(false);
                    return Handled::Yes;
                }
                Handled::No
            })
        })
    }
}

fn command_groups<K: kivact_core::state::ItemKey>(
    visible: Value<Vec<K>>,
    commands: Value<Vec<Command<K>>>,
    index: Value<Index<K>>,
) -> Vec<CommandGroup<K>> {
    let mut out = Vec::<CommandGroup<K>>::new();
    let mut last: Option<Option<String>> = None;
    visible.with(|keys| {
        index.with(|index| {
            commands.with(|all| {
                for key in keys {
                    let Some(command) = index.source(key).and_then(|at| all.get(at)) else {
                        continue;
                    };
                    let group = command.group.as_ref().map(|g| g.get());
                    if last.as_ref() != Some(&group) {
                        out.push(CommandGroup {
                            index: out.len(),
                            heading: command.group.clone(),
                            commands: Vec::new(),
                        });
                        last = Some(group);
                    }
                    if let Some(run) = out.last_mut() {
                        run.commands.push(command.clone());
                    }
                }
            })
        })
    });
    out
}
