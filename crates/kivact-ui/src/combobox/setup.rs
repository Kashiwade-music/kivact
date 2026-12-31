//! Role: The state of one combobox: its list, its selection and the labels it has shown.

use super::labels::label;
use super::notices::Notices;
use crate::control_semantics::ControlSemantics;
use crate::control_size::ControlSize;
use crate::select::rows::OptionContent;
use kivact_core::state::{Callback, ItemKey, Signal, Value, binding, memo, signal};
use kivact_core::view::{EditPhase, Variants};
use kivact_interaction::{
    ComboboxApi, ComboboxOptions, EditSession, ListItem, Selection, known_options, use_combobox,
};
use std::collections::HashSet;
use std::pin::Pin;
use std::rc::Rc;
use std::time::Duration;

/// Whether the typed text matches an option's label.
pub(super) type Matcher = Rc<dyn Fn(&str, &str) -> bool>;

/// Fetches the options for the typed text.
pub(super) type Search<K> =
    Rc<dyn Fn(String) -> Pin<Box<dyn Future<Output = kivact_core::Result<Vec<ListItem<K>>>>>>>;

/// Where a combobox takes its options from and when it shows them.
pub(super) struct Source<K: ItemKey> {
    pub(super) items: Value<Vec<ListItem<K>>>,
    /// Nothing is chosen while it is on.
    pub(super) disabled: Value<bool>,
    pub(super) query: Option<Signal<String>>,
    pub(super) open: Signal<bool>,
    /// The list belongs to the layout or to a popup around it.
    pub(super) inline: bool,
    pub(super) auto_highlight: bool,
    pub(super) matcher: Option<Matcher>,
    pub(super) exclude_selected: bool,
    pub(super) search: Option<Search<K>>,
    pub(super) debounce: Value<Duration>,
}

/// The list and the selection every part of a combobox reads and writes.
pub(super) struct Model<K: ItemKey> {
    pub(super) list: ComboboxApi<K>,
    /// The caller's selection; a write is one edit, and a changed set of
    /// several is announced.
    pub(super) selection: Selection<K>,
    /// The options with the chosen ones a later result no longer has, so that
    /// a choice keeps its label.
    pub(super) known: Value<Vec<ListItem<K>>>,
    pub(super) notices: Notices,
}

impl<K: ItemKey> Copy for Model<K> {}
impl<K: ItemKey> Clone for Model<K> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<K: ItemKey> Model<K> {
    /// The model over the caller's `selection`; `chosen` runs after a single
    /// choice was written.
    pub(super) fn new(
        source: Source<K>,
        selection: Selection<K>,
        on_edit: Option<Callback<EditPhase>>,
        chosen: impl Fn() + 'static,
    ) -> Self {
        let edit = EditSession::new(|(): ()| {});
        if let Some(on_edit) = on_edit {
            edit.on_edit(move |phase| on_edit.call(phase));
        }
        let retained = known_options(source.items);
        let known = retained.values();
        let notices = Notices::new();
        let disabled = source.disabled;
        let selection = match selection {
            Selection::Single(value) => Selection::Single(binding(value, move |next| {
                if disabled.get_untracked() {
                    return;
                }
                edit.once((), || value.set(next));
                chosen();
            })),
            Selection::Multiple(value) => Selection::Multiple(binding(value, move |next| {
                if disabled.get_untracked() {
                    return;
                }
                edit.once((), || {
                    let before = value.get_untracked();
                    let labels = known.get_untracked();
                    value.set(next);
                    notices.accepted(&before, &value.get_untracked(), &labels);
                });
            })),
        };
        let list = list(&source, selection);
        let (items, shown) = (source.items, list.options());
        // A search replaces the options: the caller's own ones still name a choice.
        let named = memo(move || {
            let mut rows = shown.get();
            let mut keys: HashSet<K> = rows.iter().map(|row| row.key().clone()).collect();
            let others = items.get().into_iter();
            rows.extend(others.filter(|item| keys.insert(item.key().clone())));
            rows
        });
        retained.follow(named, selection);
        Self {
            list,
            selection,
            known,
            notices,
        }
    }

    /// The labels of the chosen options, joined; empty without a choice.
    pub(super) fn chosen_text(self) -> Value<String> {
        let Self {
            selection, known, ..
        } = self;
        memo(move || match selection {
            Selection::Single(value) => value.with(|key| {
                key.as_ref()
                    .map(|key| label(known, key))
                    .unwrap_or_default()
            }),
            Selection::Multiple(values) => values.with(|keys| {
                let labels: Vec<_> = keys.iter().map(|key| label(known, key)).collect();
                labels.join(", ")
            }),
        })
    }

    /// Whether anything is chosen.
    pub(super) fn has_choice(self) -> Value<bool> {
        let selection = self.selection;
        memo(move || match selection {
            Selection::Single(value) => value.with(Option::is_some),
            Selection::Multiple(values) => values.with(|keys| !keys.is_empty()),
        })
    }

    /// Drop every choice and the typed text.
    pub(super) fn clear(self) {
        match self.selection {
            Selection::Single(value) => value.set(None),
            Selection::Multiple(values) => values.set(Vec::new()),
        }
        self.list.query().set(String::new());
        self.list.hide();
    }
}

/// The list over `source`: its options, filtered by the typed text.
fn list<K: ItemKey>(source: &Source<K>, selection: Selection<K>) -> ComboboxApi<K> {
    let query = source.query.unwrap_or_else(|| signal(String::new()));
    let mut list = use_combobox(
        source.items,
        selection,
        query,
        source.open,
        ComboboxOptions {
            inline: source.inline,
            auto_highlight: source.auto_highlight,
        },
    )
    .debounce(source.debounce);
    let fetched = source.search.is_some();
    if let Some(search) = source.search.clone() {
        list = list.search(move |query| search(query));
    }
    let (inline, exclude_selected) = (source.inline, source.exclude_selected);
    let matcher = source.matcher.clone();
    let filtering = list.is_filtering();
    list.filter(move |query, item| {
        if exclude_selected && selection.contains(item.key()) {
            return false;
        }
        // A popup list shows everything until the user types; its field still
        // holds the chosen label.
        if fetched || !(inline || filtering.get()) {
            return true;
        }
        let query = query.trim();
        match &matcher {
            Some(matches) => matches(query, &item.label()),
            None => item.label().to_lowercase().contains(&query.to_lowercase()),
        }
    })
}

/// How the parts of a combobox look and are named.
#[derive(Clone)]
pub(super) struct Face<K: ItemKey> {
    pub(super) name: Value<String>,
    /// The marks of the field, or of the trigger that opens it.
    pub(super) semantics: ControlSemantics,
    /// What the list shows when nothing matches.
    pub(super) empty: Value<String>,
    pub(super) disabled: Value<bool>,
    pub(super) invalid: Value<bool>,
    pub(super) size: Value<ControlSize>,
    pub(super) variants: Variants,
    pub(super) item: Option<OptionContent<K>>,
    pub(super) separators: bool,
    /// Whether text without a matching option stays in the editor.
    pub(super) free_text: bool,
}

/// Whether the choices are drawn as chips in the frame.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Chips {
    Hidden,
    Fixed,
    Removable,
}
