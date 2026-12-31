//! Role: The option rows of the select and the combobox, under group headings.

use crate::control_size::ControlSize;
use crate::layer::with_recipe_style;
use crate::recipe::{Look, Recipe};
use crate::row_group::row_group;
use crate::select::look::{SelectSheetOption, SelectTheme};

use kivact_core::custom::{Part, PartState};
use kivact_core::state::{ItemKey, Value, memo};
use kivact_core::style::{style, use_theme};
use kivact_core::view::{
    IntoView, Node, NodeRef, Variants, View, dynamic, for_each, icon, node, text,
};
use kivact_interaction::{ListItem, ListItemState};
use std::rc::Rc;

/// What an option row shows, from its item and its state; `None` for the
/// standard content.
pub(crate) type OptionContent<K> =
    Rc<dyn Fn(Value<ListItem<K>>, Value<ListItemState>) -> Option<View>>;

/// What the caller builds for every option, from its item and its state.
pub(crate) type CustomContent<K> = Rc<dyn Fn(Value<ListItem<K>>, Value<ListItemState>) -> View>;

/// The caller's `content` for every option.
pub(crate) fn custom_content<K: ItemKey>(content: CustomContent<K>) -> OptionContent<K> {
    Rc::new(move |item, state| Some(content(item, state)))
}

/// How the options of one list are drawn, with the option recipes of
/// [`SelectTheme`].
#[derive(Clone)]
pub(crate) struct OptionRows<K: ItemKey> {
    /// The options the list shows.
    pub(crate) items: Value<Vec<ListItem<K>>>,
    /// The caller's content of a row, in place of the standard one.
    pub(crate) content: Option<OptionContent<K>>,
    /// Whether a line parts the groups.
    pub(crate) separators: bool,
    pub(crate) variants: Variants,
    /// The size of the control, for rows in a touch sheet.
    pub(crate) sheet: Option<Value<ControlSize>>,
}

impl<K: ItemKey> OptionRows<K> {
    /// The rows: neighbours with the same [`ListItem::group`] are a
    /// `Role::Group` named by their heading, which is drawn over them. `part`
    /// is the behavior of an option and `text_ref` the reference its text is
    /// bound to, if any.
    pub(crate) fn view(
        self,
        part: impl Fn(K) -> Part<ListItemState> + 'static,
        text_ref: impl Fn(&K) -> Option<NodeRef> + 'static,
    ) -> View {
        let items = self.items;
        let groups = memo(move || items.with(|items| groups_of(items)));
        let rows = Rc::new(self);
        let row: Rc<dyn Fn(Value<ListItem<K>>) -> View> = {
            let rows = rows.clone();
            Rc::new(move |item| {
                let key = item.with_untracked(|item| item.key().clone());
                let text_ref = text_ref(&key);
                rows.row(item, part(key), text_ref)
            })
        };
        for_each(
            groups,
            |group| (group.index, group.heading.is_some()),
            move |group| rows.group(group, row.clone()),
        )
        .into_view()
    }

    /// One group: the line before it, its heading and its rows.
    fn group(&self, group: Value<Group<K>>, row: Rc<dyn Fn(Value<ListItem<K>>) -> View>) -> View {
        let (first, headed) =
            group.with_untracked(|group| (group.index == 0, group.heading.is_some()));
        let line = (self.separators && !first).then(|| {
            with_recipe_style(
                node(),
                |r: &SelectTheme| r.separator_recipe(),
                &self.variants,
                PartState::default,
            )
        });
        let rows = for_each(
            memo(move || group.with(|group| group.items.clone())),
            |item| item.key().clone(),
            move |item| row(item),
        );
        let heading = headed.then(|| {
            let name = memo(move || group.with(|group| group.heading.clone().unwrap_or_default()));
            let heading = with_recipe_style(
                text(name),
                |r: &SelectTheme| r.group_label_recipe(),
                &self.variants,
                PartState::default,
            );
            (node().name(name), heading)
        });
        row_group(line, heading, rows)
    }

    /// One option: its icon, its label over its description and its check, or
    /// the caller's content.
    fn row(
        &self,
        item: Value<ListItem<K>>,
        part: Part<ListItemState>,
        text_ref: Option<NodeRef>,
    ) -> View {
        let state = part.state();
        let bound = |content: Node| match text_ref {
            Some(text_ref) => content.node_ref(text_ref),
            None => content,
        };
        let own = self
            .content
            .as_ref()
            .and_then(|content| content(item, state));
        let content = if let Some(own) = own {
            bound(node().style(style().flex_grow(1).min_width(0)))
                .child(own)
                .into_view()
        } else {
            let rows = self.clone();
            let label = crate::helpers::label_and_description(
                move || item.get().label(),
                move || item.get().description(),
                move |line| rows.styled(line, |r| r.description_recipe(), state),
            );
            let check = self
                .styled(node(), |r| r.check_recipe(), state)
                .child(dynamic(
                    move || state.get().selected,
                    |selected| selected.then(|| icon("check")),
                ));
            let icon = crate::helpers::item_icon(move || item.get().icon().cloned());
            (icon, bound(label), check).into_view()
        };
        self.styled(node().part(part), |r| r.option_recipe(), state)
            .child(content)
            .into_view()
    }

    /// Style a part of an option. The size of a sheet's option is read while
    /// styling, so a live size keeps the rows.
    fn styled(
        &self,
        root: Node,
        pick: fn(&SelectTheme) -> &Recipe<ListItemState>,
        state: Value<ListItemState>,
    ) -> Node {
        let (variants, sheet) = (self.variants.clone(), self.sheet);
        root.style(move || {
            let variants = match sheet {
                Some(size) => variants.clone().with(SelectSheetOption(size.get())),
                None => variants.clone(),
            };
            let theme = use_theme().get();
            pick(&theme.ext::<SelectTheme>()).style(&theme, &Look::of(state.get(), variants))
        })
    }
}

/// A run of neighbouring options with the same group.
#[derive(Clone, PartialEq)]
struct Group<K> {
    index: usize,
    /// The heading, `None` for options without a group or with an unnamed one.
    heading: Option<String>,
    items: Vec<ListItem<K>>,
}

/// The runs of neighbouring `items` with the same group.
fn groups_of<K: ItemKey>(items: &[ListItem<K>]) -> Vec<Group<K>> {
    items
        .chunk_by(|one, next| one.group() == next.group())
        .enumerate()
        .map(|(index, items)| Group {
            index,
            heading: items[0].group().filter(|heading| !heading.is_empty()),
            items: items.to_vec(),
        })
        .collect()
}
