//! Role: The menu bar component.

use crate::Menu;
use crate::layer::with_base_recipe_style;
use crate::menu::view::BarMenu;
use crate::menubar::look::MenubarTheme;
use kivact_core::custom::Caller;
use kivact_core::state::{ItemKey, memo};
use kivact_core::view::node;
use kivact_interaction::use_menubar;
use kivact_macros::component;

/// A row of menus. Each is a [`menu`](crate::menu) with its own title, rows,
/// `on_activate`, `placement` and `width`; the bar draws its trigger as a
/// title in the row.
///
/// Left and Right move the focus between the titles, Home and End to the
/// first and the last. While a menu is open they move the open menu, and so
/// does the pointer over another title.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::{menu, menubar};
///
/// fn bar() -> impl IntoView {
///     let run = |key: &'static str| println!("{key}");
///     menubar([
///         menu("File", vec![MenuEntry::item("new", "New tab")]).on_activate(run),
///         menu("Edit", vec![MenuEntry::item("undo", "Undo")]).on_activate(run),
///     ])
/// }
/// ```
#[component]
pub fn menubar<K: ItemKey>(menus: Vec<Menu<K>>, #[caller] caller: Caller) -> impl Element {
    let menus: Vec<BarMenu<K>> = menus.into_iter().map(Menu::into_bar).collect();
    let titles: Vec<_> = menus.iter().map(|menu| menu.label).collect();
    let bar = use_menubar(
        memo(move || titles.iter().map(|title| title.get()).collect::<Vec<_>>()),
        menus.iter().map(|menu| menu.behavior).collect(),
    );
    let part = bar.bar();
    let state = part.state();
    let menus: Vec<_> = menus
        .into_iter()
        .enumerate()
        .map(|(at, menu)| menu.into_view(bar.item(at)))
        .collect();
    with_base_recipe_style(
        node(),
        |r: &MenubarTheme| r.root_recipe(),
        &caller.variants(),
        move || state.get(),
    )
    .part(part)
    .child(menus)
}
