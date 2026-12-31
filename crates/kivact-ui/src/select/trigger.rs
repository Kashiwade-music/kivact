//! Role: The face of a select's trigger, shared with the combobox.

use crate::button_group::joined;
use crate::button_group::look::ButtonGroupMemberKind;
use crate::control_size::ControlSize;
use crate::layer::{with_base_recipe_style, with_recipe_style};
use crate::select::look::{SelectTheme, SelectTriggerState};
use kivact_core::custom::Part;
use kivact_core::state::Value;
use kivact_core::view::{Node, NodeRef, Variants, View, column, icon, node};
use kivact_interaction::PopupState;

/// What a trigger shows: an icon, its text and the theme's `chevron-down`.
pub(crate) struct TriggerFace {
    pub(crate) icon: Option<View>,
    pub(crate) value: View,
    /// Bound to the box of the text.
    pub(crate) value_ref: NodeRef,
    pub(crate) size: Value<ControlSize>,
    /// Whether the text is the placeholder.
    pub(crate) placeholder: Value<bool>,
    pub(crate) invalid: Option<Value<bool>>,
    /// Whether the list has a search field.
    pub(crate) searchable: bool,
    pub(crate) variants: Variants,
}

impl TriggerFace {
    /// Draw the trigger on `root`, which takes the behavior `part`.
    pub(crate) fn view(self, root: Node, part: Part<PopupState>) -> Node {
        let Self {
            icon: start,
            value,
            value_ref,
            size,
            placeholder,
            invalid,
            searchable,
            variants,
        } = self;
        let state = part.state();
        let value = with_recipe_style(
            column(value).node_ref(value_ref),
            |r: &SelectTheme| r.value_recipe(),
            &variants,
            move || state.get(),
        );
        let indicator = with_recipe_style(
            node(),
            |r: &SelectTheme| r.indicator_recipe(),
            &variants,
            move || state.get(),
        )
        .child(icon("chevron-down"));
        let root = with_base_recipe_style(
            root.part(part).child((start, value, indicator)),
            |r: &SelectTheme| r.trigger_recipe(),
            &variants,
            move || {
                let PopupState { input, open } = state.get();
                SelectTriggerState {
                    input,
                    open,
                    placeholder: placeholder.get(),
                    invalid: invalid.is_some_and(|invalid| invalid.get()),
                    searchable,
                    size: size.get(),
                }
            },
        );
        joined(root, &variants, ButtonGroupMemberKind::Plain)
    }
}
