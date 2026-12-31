//! Role: Apply theme recipe styles before caller overrides without extra nodes.
use crate::recipe::Recipe;
use kivact_core::style::{ThemeExtension, use_theme};
use kivact_core::view::Element;
use kivact_core::view::Variants;
use std::rc::Rc;

/// The looks of a part: its `own` over those it `inherited` from the group or
/// the component around it.
pub(crate) fn over_inherited(own: &Variants, inherited: &Variants) -> Variants {
    let mut looks = inherited.clone();
    looks.merge(own);
    looks
}

/// `root` styled by the recipe `pick` chooses from the component's theme
/// table `T` in the theme in effect, given `state` and the component's
/// `variants`, under the caller's later styles.
pub(crate) fn with_recipe_style<N: Element, T: ThemeExtension + Default, S: 'static>(
    root: N,
    pick: fn(&T) -> &Recipe<S>,
    variants: &Variants,
    state: impl Fn() -> S + 'static,
) -> N {
    let variants = variants.clone();
    let name = pick(&T::default()).name();
    root.recipe_style(Rc::new(move || name), move || {
        let theme = use_theme().get();
        pick(&theme.ext::<T>()).style(&theme, &crate::recipe::Look::of(state(), variants.clone()))
    })
}

/// [`with_recipe_style`] for a builder whose state is known only once it
/// is complete: the recipe is the root's base style, below every
/// `.style(..)` of the caller whatever the order of the calls.
pub(crate) fn with_base_recipe_style<N: Element, T: ThemeExtension + Default, S: 'static>(
    root: N,
    pick: fn(&T) -> &Recipe<S>,
    variants: &Variants,
    state: impl Fn() -> S + 'static,
) -> N {
    let variants = variants.clone();
    let name = pick(&T::default()).name();
    root.with_node(|node| {
        node.base_recipe_style(Rc::new(move || name), move || {
            let theme = use_theme().get();
            pick(&theme.ext::<T>())
                .style(&theme, &crate::recipe::Look::of(state(), variants.clone()))
        })
    })
}
