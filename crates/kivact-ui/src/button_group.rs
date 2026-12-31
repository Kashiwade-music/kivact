//! Role: Group arbitrary action controls into one native roving focus scope.
pub(crate) mod look;
mod view;
pub use view::{
    ButtonGroup, ButtonGroupSeparator, ButtonGroupText, button_group, button_group_separator,
    button_group_text,
};
pub(crate) use view::{fills_group, joined, joined_row};
