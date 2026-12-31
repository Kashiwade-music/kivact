//! Role: The disclosure group (accordion): sections over one selection.

use crate::disclosure::look::DisclosureGroupPosition;
use crate::disclosure::view::{GroupPlace, Section};
use kivact_core::custom::Caller;
use kivact_core::state::{IntoText, IntoValue, Value};
use kivact_core::style::Style;
use kivact_core::view::{IntoView, IntoViewFn, View, ViewFn, column};
use kivact_interaction::{IntoSelection, use_disclosure_group};
use kivact_macros::component;

/// One section of a [`disclosure_group`]: its key, its title and what builds
/// its content.
pub struct DisclosureItem<K> {
    key: K,
    title: Value<String>,
    title_content: Option<View>,
    content: ViewFn,
    disabled: Option<Value<bool>>,
    style: Option<Value<Style>>,
}

impl<K> DisclosureItem<K> {
    /// A section titled `title` that shows what `content` builds while `key`
    /// is selected.
    #[track_caller]
    pub fn new<V: IntoView>(key: K, title: impl IntoText, content: impl IntoViewFn<V>) -> Self {
        Self {
            key,
            title: title.into_text_value(),
            title_content: None,
            content: content.into_view_fn(),
            disabled: None,
            style: None,
        }
    }

    /// Shows `content` in the title row in place of the title's text, for an
    /// icon or a badge beside it. The title still names the section.
    pub fn title_content(mut self, content: impl IntoView) -> Self {
        self.title_content = Some(content.into_view());
        self
    }

    /// Keeps the section as it is: while `disabled` is true its trigger takes
    /// no input.
    #[track_caller]
    pub fn disabled(mut self, disabled: impl IntoValue<bool>) -> Self {
        self.disabled = Some(disabled.into_value());
        self
    }

    /// The look of this section, over the theme's: a padding, or a background
    /// that follows the open state.
    #[track_caller]
    pub fn style(mut self, style: impl IntoValue<Style>) -> Self {
        self.style = Some(style.into_value());
        self
    }
}

/// An accordion: titled sections whose open ones are the keys in `selected`.
///
/// A `Signal<Option<K>>` holds one key, so opening a section closes the open
/// one; a `Signal<Vec<K>>` holds many. A section's title toggles its key, and
/// a selected key without a section is left alone. The theme sees where each
/// section stands in the group, so it can draw a rule between two of them.
///
/// `heading_level` is the level of the titles for assistive technology
/// (default 3). `animated` and `keep_mounted` are those of
/// [`disclosure`](crate::disclosure), for every section.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::{DisclosureItem, disclosure_group};
///
/// fn faq() -> impl IntoView {
///     let open = signal(Some("shipping"));
///     disclosure_group(
///         [
///             DisclosureItem::new("shipping", "Shipping", || text("Ships in 2 days.")),
///             DisclosureItem::new("returns", "Returns", || text("30 day returns.")),
///         ],
///         open,
///     )
/// }
/// ```
#[component]
pub fn disclosure_group<K: Clone + PartialEq, S: IntoSelection<K>>(
    items: Vec<DisclosureItem<K>>,
    selected: S,
    #[prop(default = 3u32)] heading_level: u32,
    animated: Option<Value<bool>>,
    #[prop(default = false)] keep_mounted: bool,
    #[caller] caller: Caller,
) -> impl Element {
    let group = use_disclosure_group(selected);
    let variants = caller.variants();
    let count = items.len();
    let sections: Vec<_> = items
        .into_iter()
        .enumerate()
        .map(|(index, item)| {
            let section = Section {
                title: item.title,
                title_content: item.title_content,
                open: group.panel_open(item.key),
                content: item.content,
                animated,
                keep_mounted,
                disabled: item.disabled,
                variants: variants.clone(),
                group: Some(GroupPlace {
                    position: DisclosureGroupPosition { index, count },
                    heading_level,
                }),
            }
            .titled();
            match item.style {
                Some(style) => section.style(style),
                None => section,
            }
        })
        .collect();
    column(sections)
}
