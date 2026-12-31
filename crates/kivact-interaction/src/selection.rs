//! Role: Single and multiple selections share one binding input contract.

use kivact_core::state::{Signal, binding};

/// Selection cardinality is determined by the binding's value type.
pub enum Selection<K: 'static> {
    Single(Signal<Option<K>>),
    Multiple(Signal<Vec<K>>),
}
impl<K: kivact_core::state::ItemKey> Selection<K> {
    /// Whether `key` is chosen now. A memo or an effect that asks follows the
    /// selection.
    pub fn contains(self, key: &K) -> bool {
        match self {
            Self::Single(value) => value.with(|chosen| chosen.as_ref() == Some(key)),
            Self::Multiple(values) => values.with(|keys| keys.contains(key)),
        }
    }

    /// The same selection, each write of which is one edit reported by `edit`.
    /// Setup only.
    pub(crate) fn with_edit(self, edit: crate::EditSession<()>) -> Self {
        match self {
            Self::Single(value) => Self::Single(binding(value, move |next| {
                edit.once((), || value.set(next))
            })),
            Self::Multiple(value) => Self::Multiple(binding(value, move |next| {
                edit.once((), || value.set(next))
            })),
        }
    }
}
impl<K: 'static> Copy for Selection<K> {}
impl<K: 'static> Clone for Selection<K> {
    fn clone(&self) -> Self {
        *self
    }
}

/// Pass a Signal of `Option<K>` for one key, or `Vec<K>` for many keys.
#[diagnostic::on_unimplemented(
    message = "selection needs a signal of Option<K> or Vec<K>",
    note = "pass a Signal of Option<K> (single) or Vec<K> (multiple)"
)]
pub trait IntoSelection<K: 'static>: crate::sealed::IntoSelectionSeal<K> {
    fn into_selection(self) -> Selection<K>;
}
impl<K: 'static> crate::sealed::IntoSelectionSeal<K> for Signal<Option<K>> {}
impl<K: 'static> crate::sealed::IntoSelectionSeal<K> for Signal<Vec<K>> {}
impl<K: 'static> IntoSelection<K> for Signal<Option<K>> {
    fn into_selection(self) -> Selection<K> {
        Selection::Single(self)
    }
}
impl<K: 'static> IntoSelection<K> for Signal<Vec<K>> {
    fn into_selection(self) -> Selection<K> {
        Selection::Multiple(self)
    }
}

impl<K: 'static> crate::sealed::IntoSelectionSeal<K> for Selection<K> {}
impl<K: 'static> IntoSelection<K> for Selection<K> {
    fn into_selection(self) -> Selection<K> {
        self
    }
}
