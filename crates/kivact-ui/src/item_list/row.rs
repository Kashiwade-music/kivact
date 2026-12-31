//! Role: The item row component: its media, text, actions, bands and marker.

use crate::item_list::context::ItemContext;
use crate::item_list::look::{ItemListTheme, ItemRowState};
use crate::item_list::{ItemListMarker, ItemPosition};
use crate::layer::{over_inherited, with_base_recipe_style};
use crate::recipe::Recipe;
use kivact_core::custom::{Caller, part};
use kivact_core::state::{Value, memo};
use kivact_core::style::{Style, TextOverflow, style, use_theme};
use kivact_core::view::{
    IntoView, Node, NodeRef, Role, Variants, View, node, node_ref, show, text,
};
use kivact_macros::component;

/// A row of information titled `title`, alone or in an [`item_list`](crate::item_list).
///
/// `media(..)` puts a picture or an icon before the text, `actions(..)` puts
/// buttons after it, and `.description(..)` adds the text under the title.
/// `header(..)` and `footer(..)` are bands across the row above and below them.
/// `title_content(..)` and `description_content(..)` draw views in place of the
/// plain texts; `title` stays the row's name.
///
/// `.on_press(..)` makes the whole row pressable, by pointer and keyboard.
/// `delegate_to(target)` instead activates `target`, a control inside the row,
/// so that the row adds no tab stop of its own.
///
/// `marker(..)` replaces the marker the list draws before the row. Rows of a
/// `for_each` have to give their place with `position(..)`; the fixed rows of an
/// `item_list` know it. `title_lines` and `description_lines` limit the plain
/// texts (`None` lets them wrap freely); without them the theme decides.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::{item_list, item_row};
///
/// fn inbox() -> impl IntoView {
///     item_list((
///         item_row("Invoice")
///             .media(icon("inbox"))
///             .description("Due on Friday")
///             .actions(button("Pay")),
///         item_row("Receipt").on_press(|| {}),
///     ))
/// }
/// ```
#[component]
pub fn item_row(
    title: Value<String>,
    title_content: Option<View>,
    description_content: Option<View>,
    media: Option<View>,
    actions: Option<View>,
    header: Option<View>,
    footer: Option<View>,
    marker: Option<View>,
    delegate_to: Option<NodeRef>,
    position: Option<Value<ItemPosition>>,
    title_lines: Option<Value<Option<u32>>>,
    description_lines: Option<Value<Option<u32>>>,
    #[caller] caller: Caller,
) -> impl Element {
    let context = crate::item_list::context::current();
    let variants = over_inherited(&caller.variants(), &context.variants);
    let pressable = caller.has_press();
    let description = description_content.or_else(|| {
        let limit = line_limit(description_lines, |t| *t.description_lines_value());
        caller.description().map(|value| limited(value, limit))
    });
    let title_view = title_content
        .unwrap_or_else(|| limited(title, line_limit(title_lines, |t| *t.title_lines_value())));
    if let (None, Some(place)) = (position, context.place) {
        place.take(caller.at());
    }
    let fixed = context.place.map(|place| place.position);
    let placed = position.is_some() || fixed.is_some();
    let position = memo(move || position.map(|position| position.get()).or(fixed));
    let has_description = description.is_some();
    let part = part(move |input| ItemRowState {
        input,
        has_description,
        actionable: pressable || delegate_to.is_some(),
        position: position.get(),
        marker: context.marker.get(),
        start: context.start.get(),
    });
    let parts = RowParts {
        state: part.state(),
        variants,
    };
    let description_ref = node_ref();
    let content = parts.view(
        (
            parts.view(title_view, |r| r.title_recipe()),
            description.map(|view| {
                parts
                    .view(view, |r| r.description_recipe())
                    .node_ref(description_ref)
            }),
        ),
        |r| r.content_recipe(),
    );
    let body = parts.view(
        (
            parts.marker(marker, &context),
            media.map(|view| parts.view(view, |r| r.media_recipe())),
            content,
            actions.map(|view| parts.view(view, |r| r.actions_recipe())),
        ),
        |r| r.body_recipe(),
    );
    let mut root = node().role(Role::ListItem).name(title).part(part);
    if placed {
        root = root
            .pos_in_set(move || {
                position
                    .get()
                    .map_or(0, |p| saturate(p.index.saturating_add(1)))
            })
            .set_size(move || position.get().map_or(0, |p| saturate(p.count)));
    }
    if has_description {
        root = root.described_by(description_ref);
    }
    // The delegate takes the press, and the focus with it.
    if let Some(target) = delegate_to {
        root = root.on_press(move || target.activate());
    } else if pressable {
        root = root.focusable(true);
    }
    parts.styled(root, |r| r.item_recipe()).child((
        header.map(|view| parts.view(view, |r| r.header_recipe())),
        body,
        footer.map(|view| parts.view(view, |r| r.footer_recipe())),
    ))
}

/// What the recipes of a row's parts read.
struct RowParts {
    state: Value<ItemRowState>,
    variants: Variants,
}

impl RowParts {
    /// `root` with the look `pick` names.
    fn styled(&self, root: Node, pick: fn(&ItemListTheme) -> &Recipe<ItemRowState>) -> Node {
        let state = self.state;
        with_base_recipe_style(root, pick, &self.variants, move || state.get())
    }

    /// The part `pick` names, holding `content`.
    fn view(
        &self,
        content: impl IntoView,
        pick: fn(&ItemListTheme) -> &Recipe<ItemRowState>,
    ) -> Node {
        self.styled(node().child(content), pick)
    }

    /// The row's `own` marker, or the one the list draws while it has any.
    fn marker(&self, own: Option<View>, context: &ItemContext) -> Option<View> {
        if let Some(own) = own {
            return Some(self.view(own, |r| r.marker_recipe()).into_view());
        }
        context.place?;
        let (marker, state) = (context.marker, self.state);
        let parts = Self {
            state,
            variants: self.variants.clone(),
        };
        let shown = show(
            move || marker.get() != ItemListMarker::None,
            move || parts.view(text(move || state.with(marker_text)), |r| r.marker_recipe()),
        );
        Some(shown.into_view())
    }
}

/// The marker a list draws before the row in `state`.
fn marker_text(state: &ItemRowState) -> String {
    match state.marker {
        ItemListMarker::None => String::new(),
        ItemListMarker::Disc => "•".to_owned(),
        ItemListMarker::Circle => "◦".to_owned(),
        ItemListMarker::Decimal => {
            let index = state.position.map_or(0, |position| position.index);
            format!("{}.", u64::from(state.start) + index as u64)
        }
    }
}

/// The lines a text may take: the row's own limit, else the theme's.
fn line_limit(
    own: Option<Value<Option<u32>>>,
    theme: fn(&ItemListTheme) -> Option<u32>,
) -> Value<Option<u32>> {
    own.unwrap_or_else(|| memo(move || use_theme().with(|t| theme(&t.ext::<ItemListTheme>()))))
}

/// `value` as a text of at most `lines` lines.
fn limited(value: Value<String>, lines: Value<Option<u32>>) -> View {
    text(value)
        .style(move || line_style(lines.get()))
        .into_view()
}

fn line_style(lines: Option<u32>) -> Style {
    match lines {
        Some(lines) => style()
            .line_clamp(lines.max(1))
            .text_overflow(TextOverflow::Ellipsis),
        None => style(),
    }
}

fn saturate(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}
