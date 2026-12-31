//! Role: The disclosure component, and the section it shares with the disclosure group.

use crate::disclosure::look::{DisclosureGroupPosition, DisclosureRecipeState, DisclosureTheme};
use crate::disclosure::motion::content_motion;
use crate::layer::{with_base_recipe_style, with_recipe_style};
use kivact_core::custom::Caller;
use kivact_core::state::{IntoValue, Signal, Value, binding};
use kivact_core::style::{FlexDirection, style};
use kivact_core::view::{
    Element, IntoView, Node, Role, Variants, View, ViewFn, icon, node, show, text,
};
use kivact_interaction::{DisclosureApi, use_disclosure};
use kivact_macros::component;

/// A section titled `title` that `open` opens and closes, showing what
/// `content` builds while it is open.
///
/// The trigger is a button named and labelled by `title`, with the expanded
/// state; click, Enter, Space and assistive technology's Expand, Collapse and
/// Toggle write `open`. The content is built again each time the section opens
/// and dropped once the closing motion has finished. The look is the theme's
/// [`DisclosureTheme`]. `.disabled(..)` disables the trigger.
///
/// - `animated` moves the content's height when the section opens and closes (reduced
///   motion skips it). Without it the theme decides.
/// - `keep_mounted(true)` builds the content once and hides it while the
///   section is closed, so what it holds (the text of an input, a scroll
///   position) survives closing. It then opens and closes without motion.
/// - `always_open(true)` keeps the section open whatever `open` says; its
///   trigger is disabled.
/// - `title_content` is shown in the title row in place of the text of
///   `title`, for an icon or a badge beside it; `title` still names the section.
///
/// [`attach`](Disclosure::attach) uses a trigger of your own. Several sections
/// over one selection are a [`disclosure_group`](crate::disclosure_group).
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::disclosure;
///
/// fn shipping() -> impl IntoView {
///     let open = signal(false);
///     disclosure("Shipping", open, || text("Ships in 2 days."))
/// }
/// ```
#[component]
pub fn disclosure(
    title: Value<String>,
    open: Signal<bool>,
    content: ViewFn,
    title_content: Option<View>,
    animated: Option<Value<bool>>,
    #[prop(default = false)] keep_mounted: bool,
    #[prop(default = false)] always_open: bool,
    #[caller] caller: Caller,
) -> impl Element {
    Section {
        title,
        title_content,
        open: section_open(open, always_open),
        content,
        animated,
        keep_mounted,
        disabled: section_disabled(caller.disabled(), always_open),
        variants: caller.variants(),
        group: None,
    }
    .titled()
}

impl Disclosure {
    /// Opens and closes the section with `trigger`, a control of your own,
    /// in place of the titled row.
    ///
    /// The trigger keeps its look, name and handlers and gets the expanded
    /// state and the section's keys. The content is drawn as you build it,
    /// without the theme's look, and `title` names it for assistive
    /// technology.
    ///
    /// ```no_run
    /// use kivact::prelude::*;
    /// use kivact::ui::{button, disclosure};
    ///
    /// fn details() -> impl IntoView {
    ///     let open = signal(false);
    ///     disclosure("Order details", open, || text("Two items"))
    ///         .attach(button("Show details"))
    /// }
    /// ```
    pub fn attach<T: Element + IntoView>(self, trigger: T) -> impl Element {
        let caller = self.__root.authored();
        let section = Section {
            title: IntoValue::into_value(self.title),
            title_content: None,
            open: section_open(self.open, self.always_open),
            content: self.content,
            animated: self.animated.map(IntoValue::into_value),
            keep_mounted: self.keep_mounted,
            disabled: section_disabled(caller.disabled(), self.always_open),
            variants: caller.variants(),
            group: None,
        };
        let details = use_disclosure(section.open);
        let trigger = trigger.with_node(|root| {
            let root = match section.disabled {
                Some(disabled) => root.disabled(disabled),
                None => root,
            };
            root.part(details.trigger())
        });
        let title = section.title;
        let body = section.body(details, move || {
            node()
                .part(details.content())
                .role(Role::Group)
                .name(title)
                .style(style().flex_direction(FlexDirection::Column))
        });
        self.__root
            .style(style().flex_direction(FlexDirection::Column))
            .child((trigger, body))
    }
}

/// The open state the section edits: `open`, or a constant for an always open one.
fn section_open(open: Signal<bool>, always_open: bool) -> Signal<bool> {
    if always_open {
        binding(|| true, |_| ())
    } else {
        open
    }
}

/// The disabled state of the trigger; an always open section has nothing to toggle.
fn section_disabled(disabled: Option<Value<bool>>, always_open: bool) -> Option<Value<bool>> {
    if always_open {
        Some(true.into_value())
    } else {
        disabled
    }
}

/// Where a section stands in a disclosure group.
#[derive(Clone, Copy)]
pub(super) struct GroupPlace {
    pub(super) position: DisclosureGroupPosition,
    /// The heading level of the group's titles.
    pub(super) heading_level: u32,
}

/// One titled section, alone or in a group.
pub(super) struct Section {
    pub(super) title: Value<String>,
    /// What the title row shows in place of the title's text.
    pub(super) title_content: Option<View>,
    pub(super) open: Signal<bool>,
    pub(super) content: ViewFn,
    pub(super) animated: Option<Value<bool>>,
    pub(super) keep_mounted: bool,
    pub(super) disabled: Option<Value<bool>>,
    pub(super) variants: Variants,
    pub(super) group: Option<GroupPlace>,
}

impl Section {
    /// The column of the titled trigger over the content.
    pub(super) fn titled(mut self) -> Node {
        let details = use_disclosure(self.open);
        let position = self.group.map(|group| group.position);
        let part = details.trigger();
        let trigger_state = part.state();
        let state = move || DisclosureRecipeState::from_part(trigger_state.get(), position);
        let indicator = with_recipe_style(
            node().child(icon("chevron-down")),
            |r: &DisclosureTheme| r.indicator_recipe(),
            &self.variants,
            state,
        );
        let shown_title = match self.title_content.take() {
            Some(content) => node()
                .child(content)
                .style(style().flex_grow(1).min_width(0))
                .into_view(),
            None => text(self.title)
                .style(crate::helpers::label_style().flex_grow(1))
                .into_view(),
        };
        let root = match self.disabled {
            Some(disabled) => node().disabled(disabled),
            None => node(),
        };
        let trigger = with_recipe_style(
            root.part(part).name(self.title),
            |r: &DisclosureTheme| r.trigger_recipe(),
            &self.variants,
            state,
        )
        .child((shown_title, indicator));
        let trigger = match self.group {
            Some(group) => node()
                .role(Role::Heading)
                .level(group.heading_level)
                .child(trigger),
            None => trigger,
        };
        let root = with_base_recipe_style(
            node(),
            |r: &DisclosureTheme| r.root_recipe(),
            &self.variants,
            state,
        );
        let variants = self.variants.clone();
        let body = self.body(details, move || {
            let part = details.content();
            let content_state = part.state();
            with_recipe_style(
                node().part(part),
                |r: &DisclosureTheme| r.content_recipe(),
                &variants,
                move || DisclosureRecipeState::from_part(content_state.get(), position),
            )
        });
        root.child((trigger, body))
    }

    /// The content in the box `region` builds: mounted while open, or once.
    fn body(self, details: DisclosureApi, region: impl Fn() -> Node + 'static) -> View {
        let (content, motion) = (self.content, content_motion(self.animated));
        let build = move || region().style(motion.clone()).child(content.call(()));
        if self.keep_mounted {
            build().into_view()
        } else {
            show(details.is_open(), build).into_view()
        }
    }
}
