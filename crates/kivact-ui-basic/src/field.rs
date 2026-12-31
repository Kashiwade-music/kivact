//! Role: Field-set, grouping and separator layouts of field.tsx.

use crate::MUTED_FOREGROUND;
use crate::variants::FieldLegendVariant;
use kivact::component;
use kivact::custom::Caller;
use kivact::state::{Signal, Value, memo, on_cleanup, provide, signal, try_use_context};
use kivact::style::{FlexDirection, Justify, Position, pct, style};
use kivact::view::{Children, Element, Role, View, column, node, text};

/// A group of fields with an optional legend and description (`FieldSet`).
///
/// Created by [`field_set`]; a `Role::Group` named by the legend. Give it
/// its description with `.description(..)`, and a smaller legend with
/// `.variant(..)` ([`FieldLegendVariant`]). Put the check boxes or the radio
/// group of one question in a [`choice_group`].
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact_ui_basic as basic;
///
/// fn preferences() -> impl IntoView {
///     let (dark, compact) = (signal(false), signal(false));
///     basic::field_set(basic::choice_group((
///         checkbox("Dark mode", dark),
///         checkbox("Compact view", compact),
///     )))
///     .legend("Preferences")
///     .variant(basic::FieldLegendVariant::Label)
///     .description("Select all that apply.")
/// }
/// ```
#[component]
pub fn field_set(
    children: Children,
    legend: Option<Value<String>>,
    #[caller] caller: Caller,
) -> impl Element {
    let variants = caller.variants();
    let variant = memo(move || variants.get::<FieldLegendVariant>().unwrap_or_default());
    // `has-[>[data-slot=checkbox-group]]:gap-3`, and the same of a radio group.
    let choices = signal(0_usize);
    let gap = memo(move || if choices.get() > 0 { 12.0 } else { 16.0 });
    let children = children.into_views();
    let single = children.len() == 1;
    let children = provide(Place::Set(choices), move || children);
    let has_legend = legend.is_some();
    let legend_text = legend.map(|legend| {
        text(legend).style(move || {
            let (size, line) = match variant.get() {
                FieldLegendVariant::Legend => (14, 20.0 / 14.0),
                FieldLegendVariant::Label => (12, 16.0 / 12.0),
            };
            style()
                .font_size(size)
                .line_height(line)
                .font_weight(500)
                .margin_bottom(10)
        })
    });
    let description = caller.description().map(|description| {
        text(description).style(move || {
            // `[[data-variant=legend]+&]:-mt-1.5`, and `nth-last-2:-mt-1` over
            // one child.
            let pull = match variant.get() {
                FieldLegendVariant::Legend if has_legend => -6,
                _ if single => -4,
                _ => 0,
            };
            style()
                .font_size(12)
                .line_height(1.5)
                .margin_top(pull)
                .margin_bottom(gap.get())
                .color(MUTED_FOREGROUND)
        })
    });
    let root = node().role(Role::Group).style(
        style()
            .flex_direction(FlexDirection::Column)
            .width(pct(100))
            .flex_shrink(0.0),
    );
    let root = match legend {
        Some(legend) => root.name(legend),
        None => root,
    };
    root.child(legend_text)
        .child(description)
        .child(column(children).style(move || style().gap(gap.get())))
}

/// What a layout of this module stands in.
#[derive(Clone, Copy)]
enum Place {
    /// A field set, with the number of the choice groups it holds.
    Set(Signal<usize>),
    /// A field group.
    Group,
}

/// The choices of one question, 12 px apart: check boxes, or a radio group
/// (`FieldGroup data-slot="checkbox-group"`).
///
/// The [`field_set`] around it draws its legend, its description and the choices
/// closer together than it does with fields.
#[component]
pub fn choice_group(children: Children) -> impl Element {
    if let Some(Place::Set(count)) = try_use_context::<Place>() {
        count.update(|count| *count += 1);
        on_cleanup(move || {
            if count.try_get_untracked().is_some() {
                count.update(|count| *count -= 1);
            }
        });
    }
    let children = provide(Place::Group, move || children.into_views());
    column(children).style(style().width(pct(100)).gap(12))
}

/// A column of fields spaced 20 px (`FieldGroup`), or 16 px in a field group
/// itself.
#[component]
pub fn field_group(children: Children) -> impl Element {
    let nested = matches!(try_use_context::<Place>(), Some(Place::Group));
    let gap = if nested { 16 } else { 20 };
    let children = provide(Place::Group, move || children.into_views());
    column(children).style(style().width(pct(100)).gap(gap))
}

/// A column that stacks a label and its description tightly (`FieldContent`).
#[component]
pub fn field_content(children: View) -> impl Element {
    column(children).style(
        style()
            .flex_grow(1.0)
            .min_width(0)
            .gap(2)
            .line_height(1.375),
    )
}

/// A separator line (`FieldSeparator`), optionally with centered text: add
/// `.text(..)` for a label on the line.
#[component]
pub fn field_separator(text: Option<Value<String>>) -> impl Element {
    let line = node().with_node(|root| root.role(Role::Separator)).style(
        style()
            .position(Position::Absolute)
            .left(0)
            .right(0)
            .top(10)
            .height(1)
            .background(crate::BORDER),
    );
    let mut root = node()
        .style(
            style()
                .flex_direction(FlexDirection::Row)
                .justify_content(Justify::Center)
                .position(Position::Relative)
                .width(pct(100))
                .height(20)
                .margin_y(-8)
                .flex_shrink(0.0),
        )
        .child(line);
    if let Some(label) = text {
        root = root.child(
            kivact::view::text(label).style(
                style()
                    .font_size(12)
                    .padding_x(8)
                    .background(crate::BACKGROUND)
                    .color(MUTED_FOREGROUND)
                    .line_height(20.0 / 12.0),
            ),
        );
    }
    root
}
