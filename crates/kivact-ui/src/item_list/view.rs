//! Role: The item list component, its child positions and its header rendering.

use crate::item_list::context::{ItemContext, ItemPlace};
use crate::item_list::look::ItemListTheme;
use crate::item_list::look::{ItemListMarker, ItemPosition};
use crate::layer::{with_base_recipe_style, with_recipe_style};
use kivact_core::custom::{Caller, PartState, part};
use kivact_core::state::{Value, provide};
use kivact_core::view::{Children, Node, Orientation, Role, Variants, View, node, node_ref};
use kivact_macros::component;

/// Group rows without introducing listbox selection or another interaction owner.
///
/// A semantic list; fixed direct children receive readonly positions at mount.
/// The rows of a `for_each` are one child: each gives its own
/// [`position`](crate::ItemRow::position).
/// `header(..)` is content above the rows, inside the list, that labels it. `marker(..)`
/// generates decorative markers from each actual row position, and `start(..)`
/// is the first number for decimal markers (position semantics stay one based).
/// `separated(true)` draws a rule between the fixed children; the rules are not
/// rows, so they do not count in the positions.
#[component]
pub fn item_list(
    children: Children,
    header: Option<View>,
    #[prop(default = ItemListMarker::None)] marker: Value<ItemListMarker>,
    #[prop(default = 1)] start: Value<u32>,
    #[prop(default = false)] separated: bool,
    #[caller] caller: Caller,
) -> impl Element {
    let variants = caller.variants();
    let part = part(|s| s);
    let state = part.state();
    let header_ref = node_ref();
    let header = header.map(|header| {
        with_recipe_style(
            node().role(Role::Group).node_ref(header_ref).child(header),
            |r: &ItemListTheme| r.list_header_recipe(),
            &variants,
            move || state.get(),
        )
    });
    let mut root = node().role(Role::List);
    if header.is_some() {
        root = root.labelled_by(header_ref);
    }
    let children = children.into_views();
    let count = children.len();
    let mut rows = Vec::with_capacity(if separated { count * 2 } else { count });
    for (index, child) in children.into_iter().enumerate() {
        if separated && index > 0 {
            rows.push(separator(&variants, state).into_view());
        }
        let context = ItemContext {
            place: Some(ItemPlace::new(ItemPosition { index, count })),
            marker,
            start,
            variants: variants.clone(),
        };
        rows.push(provide(context, move || child));
    }
    with_base_recipe_style(
        root.part(part),
        |r: &ItemListTheme| r.root_recipe(),
        &variants,
        move || state.get(),
    )
    .child((header, rows))
}

/// The rule between two rows, for assistive technology a separator.
fn separator(variants: &Variants, state: Value<PartState>) -> Node {
    with_base_recipe_style(
        node()
            .role(Role::Separator)
            .orientation(Orientation::Horizontal),
        |r: &ItemListTheme| r.separator_recipe(),
        variants,
        move || state.get(),
    )
}
