//! Role: The breadcrumb component, its item entries and separators.

use crate::breadcrumb::look::BreadcrumbTheme;
use crate::theme::BreadcrumbItemState;
use kivact_core::custom::Caller;
use kivact_core::state::{Callback, Value, memo};
use kivact_core::style::use_theme;
use kivact_core::view::{CurrentItem, IntoView, Role, View, ViewFn, dynamic, icon, node, text};
use kivact_interaction::ListItem;
use kivact_macros::component;
use std::rc::Rc;

type ItemSlot<K> = Rc<dyn Fn(ListItem<K>) -> View>;

/// The trail of pages to where the user is.
///
/// The last item is the current page; `current` names another, or none with
/// `None`. The other items are links that run `on_activate` with their key; a
/// disabled item is not a link. `item` replaces what an item shows, and
/// `separator` the mark between two items, which the theme draws otherwise.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::breadcrumb;
///
/// fn trail() -> impl IntoView {
///     breadcrumb([ListItem::new("/", "Home"), ListItem::new("/docs", "Docs")])
///         .on_activate(|path: &'static str| println!("{path}"))
/// }
/// ```
#[component]
pub fn breadcrumb<K: Clone + PartialEq + 'static>(
    items: Value<Vec<ListItem<K>>>,
    current: Option<Value<Option<K>>>,
    on_activate: Option<Callback<K>>,
    item: Option<Rc<dyn Fn(ListItem<K>) -> View>>,
    separator: Option<ViewFn>,
    #[caller] caller: Caller,
) -> impl Element {
    let variants = caller.variants();
    let child_variants = variants.clone();
    let theme = use_theme();
    let separator = separator.unwrap_or_else(|| {
        ViewFn::from(move |()| {
            let mark = theme.with(|theme| {
                theme
                    .ext::<BreadcrumbTheme>()
                    .separator_icon_value()
                    .clone()
            });
            match mark {
                Some(mark) => icon(mark).into_view(),
                None => text("/").into_view(),
            }
        })
    });
    let source = memo(move || {
        let items = items.get();
        let current = match &current {
            None => items.last().map(|item| item.key().clone()),
            Some(value) => value.get(),
        };
        (items, current)
    });
    let contents = dynamic(source, move |(items, current)| {
        let mut children = Vec::new();
        for (at, entry) in items.into_iter().enumerate() {
            if at > 0 {
                children.push(
                    crate::layer::with_recipe_style(
                        node(),
                        |r: &BreadcrumbTheme| r.separator_recipe(),
                        &child_variants,
                        || (),
                    )
                    .child(separator.call(()))
                    .into_view(),
                );
            }
            let current = current.as_ref() == Some(entry.key());
            let entry_node = breadcrumb_entry(
                entry,
                current,
                on_activate.as_ref(),
                item.as_ref(),
                &child_variants,
            );
            children.push(node().role(Role::ListItem).child(entry_node).into_view());
        }
        children
    });
    crate::layer::with_base_recipe_style(
        node()
            .role(Role::Navigation)
            .name(kivact_core::i18n::message("breadcrumb.label", "Breadcrumb")),
        |r: &BreadcrumbTheme| r.root_recipe(),
        &variants,
        || (),
    )
    .child(
        crate::layer::with_recipe_style(
            node().role(Role::List),
            |r: &BreadcrumbTheme| r.list_recipe(),
            &variants,
            || (),
        )
        .child(contents),
    )
}

/// An item: the current page, a link, or a plain label.
fn breadcrumb_entry<K: Clone + PartialEq + 'static>(
    entry: ListItem<K>,
    current: bool,
    activate: Option<&Callback<K>>,
    item: Option<&ItemSlot<K>>,
    variants: &kivact_core::view::Variants,
) -> View {
    let label = entry.label();
    let link = activate.filter(|_| !current && !entry.is_disabled());
    if let Some(activate) = link {
        let (activate, key) = (*activate, entry.key().clone());
        let part = kivact_interaction::use_button().control();
        let input = part.state();
        let body = match item {
            Some(slot) => slot(entry),
            None => text(label.clone()).into_view(),
        };
        return crate::layer::with_recipe_style(
            node()
                .part(part)
                .name(label)
                .role(Role::Link)
                .on_press(move || activate.call(key.clone()))
                .child(body),
            |r: &BreadcrumbTheme| r.item_recipe(),
            variants,
            move || BreadcrumbItemState::Link(input.get()),
        )
        .into_view();
    }
    let (state, page) = if current {
        (BreadcrumbItemState::Current, Some(CurrentItem::Page))
    } else {
        (BreadcrumbItemState::Label, None)
    };
    let shown = match item {
        Some(slot) => node().role(Role::Generic).name(label).child(slot(entry)),
        None => text(label),
    };
    crate::layer::with_recipe_style(
        shown.current_item(page),
        |r: &BreadcrumbTheme| r.item_recipe(),
        variants,
        move || state,
    )
    .into_view()
}
