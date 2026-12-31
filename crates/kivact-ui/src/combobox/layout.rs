//! Role: Where a combobox shows its field, its choice and its list.

use crate::SelectPresentation;
use kivact_core::view::View;

/// Where a [`combobox`](crate::combobox) shows its field, its choice and its
/// list, with the options of each layout.
pub enum ComboboxLayout {
    /// A field that shows the choice; the list opens in a popup under it.
    Field {
        /// Whether a button in the field (the theme's `chevron-down`) opens
        /// and closes the list. Typing, the arrow keys and a press on the
        /// field open it in any case.
        toggle: bool,
        /// Where a touch opens the list.
        presentation: SelectPresentation,
    },
    /// The same for several choices, drawn as chips before the text.
    Chips {
        /// Whether each chip has a button that removes its choice.
        removable: bool,
        /// Where a touch opens the list.
        presentation: SelectPresentation,
    },
    /// A field over a list that stays in the layout.
    Inline,
    /// A trigger like a select's, which shows the choice; its popup holds the
    /// field over the list.
    Trigger {
        /// Drawn in the trigger in place of the labels of the choice.
        value: Option<View>,
    },
}

impl ComboboxLayout {
    /// A field with a button that opens the list in a popup: the layout of a
    /// combobox that is given none.
    pub const fn field() -> Self {
        Self::Field {
            toggle: true,
            presentation: SelectPresentation::Popover,
        }
    }

    /// Several choices as chips, each with a button that removes it.
    pub const fn chips() -> Self {
        Self::Chips {
            removable: true,
            presentation: SelectPresentation::Popover,
        }
    }

    /// A trigger that shows the labels of the choice.
    pub const fn trigger() -> Self {
        Self::Trigger { value: None }
    }
}

impl Default for ComboboxLayout {
    fn default() -> Self {
        Self::field()
    }
}
