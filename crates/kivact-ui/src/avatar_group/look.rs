//! Role: The avatar group recipe states, recipe table and default looks.

use crate::ControlSize;
use crate::recipe::recipe_table;
use crate::theme::Look;
use kivact_core::style::{Align, Style, Theme, style};
use kivact_core::style::{Length, ThemeVar};

/// The overlap of adjacent avatars in a group, in logical px.
pub static OVERLAP_VAR: ThemeVar<f64> = ThemeVar::new("avatar_group.overlap", 8.0);
/// [`OVERLAP_VAR`] as a length for a style.
pub const OVERLAP: Length = Length::var(&OVERLAP_VAR);

pub(crate) fn avatar_group(_: &Theme, _: &Look<()>) -> Style {
    style().align_items(Align::Center)
}

pub(crate) fn avatar_group_member(_: &Theme, _: &Look<AvatarGroupMemberState>) -> Style {
    style()
}

pub(crate) fn avatar_group_overflow(_: &Theme, _: &Look<AvatarGroupOverflowState>) -> Style {
    style()
}

/// One avatar of a group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AvatarGroupMemberState {
    /// The place of the avatar, from 0.
    pub index: usize,
    /// The size of the group's avatars.
    pub size: ControlSize,
}

/// The count after the avatars of a group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AvatarGroupOverflowState {
    /// How many people have no avatar in the row.
    pub count: usize,
    /// The size of the group's avatars.
    pub size: ControlSize,
}

recipe_table! {
    /// The recipes of an avatar group: its root, its members and its overflow
    /// count. The group itself moves the members and the count over each other.
    AvatarGroupTheme {
        root(root_recipe): () = avatar_group,
        member(member_recipe): AvatarGroupMemberState = avatar_group_member,
        overflow(overflow_recipe): AvatarGroupOverflowState = avatar_group_overflow,
        /// The box of `overflow_content` in the count.
        overflow_content(overflow_content_recipe): AvatarGroupOverflowState = avatar_group_overflow,
    }
}
