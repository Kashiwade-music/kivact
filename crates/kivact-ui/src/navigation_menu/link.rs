//! Role: A link of a navigation menu's panel, which closes the panel when it is chosen.
//!
//! It is a builder written by hand: it runs the caller's `on_press` inside its
//! own, which a `#[component]` cannot take over.

use crate::layer::{over_inherited, with_recipe_style};
use crate::navigation_menu::look::NavigationLinkState;
use crate::navigation_menu::look::NavigationMenuTheme;
use kivact_core::UiError;
use kivact_core::state::{IntoText, IntoValue, Value, memo};
use kivact_core::view::{
    CurrentItem, Element, IntoView, Node, Role, View, column, node, node_ref, text,
};

// xtask-allow(state): independent: the optional icon and the current mark of a link, each written by its own modifier and read once when the link is mounted
/// A link with a title, and an icon and a description. Built by [`navigation_menu_link`].
pub struct NavigationMenuLink {
    root: Node,
    title: Value<String>,
    icon: Option<View>,
    current: Option<Value<bool>>,
}

/// A link titled `title`: `.on_press(..)` is what it does,
/// `.description(..)` a text under the title and `.current(..)` whether it
/// leads to the page the user is on. In a panel of a
/// [`navigation_menu`](crate::navigation_menu) it then closes the panel.
#[track_caller]
pub fn navigation_menu_link(title: impl IntoText) -> NavigationMenuLink {
    let title = title.into_text_value();
    NavigationMenuLink {
        root: node().role(Role::Link).name(title),
        title,
        icon: None,
        current: None,
    }
}
impl NavigationMenuLink {
    /// The icon before the title.
    pub fn icon(mut self, icon: impl IntoView) -> Self {
        self.icon = Some(icon.into_view());
        self
    }

    /// Mark the link as the one of the page the user is on, while true.
    #[track_caller]
    pub fn current(mut self, current: impl IntoValue<bool>) -> Self {
        self.current = Some(current.into_value());
        self
    }
}
impl Element for NavigationMenuLink {
    fn node_mut(&mut self) -> &mut Node {
        &mut self.root
    }
}
impl IntoView for NavigationMenuLink {
    fn into_view(mut self) -> View {
        let context = crate::navigation_menu::context::current();
        let variants = match &context {
            Some(context) => over_inherited(&self.root.authored().variants(), &context.variants),
            None => self.root.authored().variants(),
        };
        let current = self.current;
        let role = self.root.accessible_role().unwrap_or(Role::Link);
        let description = self.root.authored().description();
        let has_description = description.is_some();
        let behavior = kivact_interaction::use_button()
            .control()
            .map_state(move |input| NavigationLinkState {
                input,
                has_description,
                current: current.is_some_and(|current| current.get()),
            });
        let state = behavior.state();
        let variants = &variants;
        let title = with_recipe_style(
            text(self.title),
            |r: &NavigationMenuTheme| r.link_title_recipe(),
            variants,
            move || state.get(),
        );
        let reference = node_ref();
        let description = description.map(|description| {
            with_recipe_style(
                text(description).node_ref(reference),
                |r: &NavigationMenuTheme| r.link_description_recipe(),
                variants,
                move || state.get(),
            )
        });
        let mut root = self.root;
        if has_description {
            root = root.described_by(reference);
        }
        let icon = self.icon.map(|icon| {
            with_recipe_style(
                node().child(icon),
                |r: &NavigationMenuTheme| r.link_icon_recipe(),
                variants,
                move || state.get(),
            )
        });
        if let Some(current) = current {
            root = root.current_item(current_page(current));
        }
        let caller = root.take_press();
        with_recipe_style(
            root.part(behavior)
                .role(role)
                .on_press(move || -> Result<(), UiError> {
                    if let Some(caller) = &caller {
                        caller.call(None)?;
                    }
                    if let Some(context) = &context {
                        context.close.call(());
                    }
                    Ok(())
                }),
            |r: &NavigationMenuTheme| r.link_recipe(),
            variants,
            move || state.get(),
        )
        .child((icon, column((title, description))))
        .into_view()
    }
}

/// What assistive technology is told about the link of the current page.
pub(super) fn current_page(current: Value<bool>) -> Value<Option<CurrentItem>> {
    memo(move || current.get().then_some(CurrentItem::Page))
}
