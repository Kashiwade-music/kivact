//! Role: The avatar group component: overlapping avatars and an overflow count.

use crate::avatar_group::look::{
    AvatarGroupMemberState, AvatarGroupOverflowState, AvatarGroupTheme, OVERLAP_VAR,
};
use crate::control_size::{ControlSize, default_control_size, provide_control_size};
use crate::layer::{with_base_recipe_style, with_recipe_style};
use kivact_core::custom::Caller;
use kivact_core::state::{Value, memo};
use kivact_core::style::{Style, style, use_theme};
use kivact_core::view::{
    Children, Node, Orientation, ReadingDirection, Role, Variants, View, node, row, show, text,
    use_direction,
};
use kivact_macros::component;
use std::rc::Rc;

/// A row of overlapping avatars, with a count of the people it does not show.
///
/// `size` is the size of the avatars and of the count; an avatar with a size
/// of its own keeps it. `max` shows only the first avatars. `total` is the
/// number of people when it is more than the avatars given.
/// `overflow_content` shows a view, such as an icon, in place of "+3".
#[component]
pub fn avatar_group(
    children: Children,
    size: Option<Value<ControlSize>>,
    #[prop(default = usize::MAX)] max: Value<usize>,
    total: Option<Value<usize>>,
    overlap: Option<Value<f64>>,
    overflow_content: Option<Rc<dyn Fn(Value<usize>) -> View>>,
    #[caller] caller: Caller,
) -> impl Element {
    let variants = caller.variants();
    let size = size.unwrap_or_else(default_control_size);
    let direction = use_direction();
    let member_variants = variants.clone();
    let members = provide_control_size(size, move || {
        let children = children.into_views();
        let given = children.len();
        let hidden = memo(move || {
            total
                .map_or(given, |total| total.get().max(given))
                .saturating_sub(given.min(max.get()))
        });
        let members = children
            .into_iter()
            .enumerate()
            .map(|(index, child)| {
                with_base_recipe_style(
                    node(),
                    |r: &AvatarGroupTheme| r.member_recipe(),
                    &member_variants,
                    move || AvatarGroupMemberState {
                        index,
                        size: size.get(),
                    },
                )
                .base_style(move || {
                    if index == 0 {
                        style()
                    } else {
                        pulled_back(overlap, direction)
                    }
                })
                .hidden(move || index >= max.get())
                .child(child)
            })
            .collect::<Vec<_>>();
        let count = show(
            move || hidden.get() > 0,
            move || {
                overflow_count(overflow_content.as_ref(), hidden, size, &member_variants)
                    .base_style(move || pulled_back(overlap, direction))
            },
        );
        (members, count)
    });
    let root = row(())
        .role(Role::Group)
        .name(kivact_core::i18n::message("avatar_group.label", "Avatars"))
        .roving_focus(Orientation::Horizontal);
    with_base_recipe_style(
        root,
        |r: &AvatarGroupTheme| r.root_recipe(),
        &variants,
        || (),
    )
    .child(members)
}

/// The count of the people without an avatar: the caller's view, or "+3".
/// Both are read as "3 more".
fn overflow_count(
    content: Option<&Rc<dyn Fn(Value<usize>) -> View>>,
    hidden: Value<usize>,
    size: Value<ControlSize>,
    variants: &Variants,
) -> Node {
    let root = node()
        .role(Role::Image)
        .name(kivact_core::i18n::message_with(
            "avatar_group.overflow",
            "{count} more",
            move || [("count", hidden.get().to_string())],
        ));
    let state = move || AvatarGroupOverflowState {
        count: hidden.get(),
        size: size.get(),
    };
    let root = match content {
        Some(content) => root.child(with_recipe_style(
            node().child(content(hidden)),
            |r: &AvatarGroupTheme| r.overflow_content_recipe(),
            variants,
            state,
        )),
        None => root.child(text(move || format!("+{}", hidden.get()))),
    };
    with_base_recipe_style(
        root,
        |r: &AvatarGroupTheme| r.overflow_recipe(),
        variants,
        state,
    )
}

/// The negative margin toward the avatar before: the caller's `overlap`, or
/// the theme's.
fn pulled_back(overlap: Option<Value<f64>>, direction: ReadingDirection) -> Style {
    let amount = overlap.map_or_else(
        || use_theme().with(|theme| theme.get(&OVERLAP_VAR)),
        |overlap| overlap.get(),
    );
    let margin = -amount.max(0.0);
    if direction == ReadingDirection::Rtl {
        style().margin_right(margin)
    } else {
        style().margin_left(margin)
    }
}
