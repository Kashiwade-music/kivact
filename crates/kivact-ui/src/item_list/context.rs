//! Role: Provide immutable direct-child list positions and appearance defaults.
use crate::helpers::report_shared_place;
use crate::item_list::ItemListMarker;
use crate::item_list::ItemPosition;
use kivact_core::state::{IntoValue, Signal, Value, on_cleanup, signal};
use kivact_core::view::Variants;
use std::panic::Location;
/// The place of a direct child of the list.
#[derive(Clone, Copy)]
pub(super) struct ItemPlace {
    pub position: ItemPosition,
    /// The rows mounted at this place: one, unless the child is a dynamic list.
    rows: Signal<usize>,
}
impl ItemPlace {
    pub(super) fn new(position: ItemPosition) -> Self {
        Self {
            position,
            rows: signal(0),
        }
    }

    /// Count the row built at `at` for as long as it is mounted, and report
    /// a second one: both would get the same number.
    pub(super) fn take(self, at: &Location<'_>) {
        if self.rows.get_untracked() > 0 {
            report_shared_place("an item_row", "item_list", at);
        }
        self.rows.update(|rows| *rows += 1);
        on_cleanup(move || self.rows.update(|rows| *rows -= 1));
    }
}
#[derive(Clone)]
pub(super) struct ItemContext {
    pub place: Option<ItemPlace>,
    pub marker: Value<ItemListMarker>,
    pub start: Value<u32>,
    pub variants: Variants,
}
impl Default for ItemContext {
    fn default() -> Self {
        Self {
            place: None,
            marker: ItemListMarker::None.into_value(),
            start: 1u32.into_value(),
            variants: Variants::default(),
        }
    }
}
pub(super) fn current() -> ItemContext {
    kivact_core::state::try_use_context::<ItemContext>().unwrap_or_default()
}
