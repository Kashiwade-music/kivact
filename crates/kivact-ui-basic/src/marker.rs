//! Role: The Lyra marker: a muted inline note with optional rules and icons.

use crate::recipe_parts::{sized_icon, tween, with_focus};
use crate::variants::MarkerVariant;
use crate::{BORDER, FOREGROUND, MUTED_FOREGROUND};
use kivact::component;
use kivact::custom::Caller;
use kivact::state::Callback;
use kivact::style::{
    Align, Cursor, FlexDirection, Style, TextDecorationLine, TransitionProp, pct, style, use_theme,
};
use kivact::view::{Node, Role, View, node, row};

/// A 1 px line that takes the free space of the marker's row.
fn rule(margin_right: f64, margin_left: f64) -> Node {
    node().style(
        style()
            .flex_grow(1.0)
            .min_width(0.0)
            .height(1.0)
            .margin_right(margin_right)
            .margin_left(margin_left)
            .background(BORDER),
    )
}

/// `flex min-h-4 w-full items-center gap-2 text-xs text-muted-foreground`,
/// with the decoration of `variant` and the states of a pressable marker.
fn marker_style(variant: MarkerVariant, pressable: bool) -> Style {
    let s = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .gap(8.0)
        .width(pct(100.0))
        .min_height(16.0)
        .font_size(12.0)
        .color(MUTED_FOREGROUND);
    let s = match variant {
        MarkerVariant::Border => s.border_bottom(1.0, BORDER).padding_bottom(8.0),
        MarkerVariant::Link => s
            .text_decoration(TextDecorationLine::UNDERLINE)
            .text_underline_offset(3.0),
        MarkerVariant::Default | MarkerVariant::Separator => s,
    };
    if pressable {
        with_focus(
            s.cursor(Cursor::Pointer)
                .hover(style().color(FOREGROUND))
                .transition(TransitionProp::TextColor, tween()),
            &use_theme().get(),
        )
    } else {
        s
    }
}

/// A muted note in a conversation, such as a date or what an assistant did.
///
/// `content` is a string or any view: [`shimmer`](crate::shimmer()) for work in
/// progress, a [`rich_text`](kivact::view::rich_text) with a part in bold.
/// `icon` stands before it and `end` at the end of the row, both 14 px.
/// `.variant(..)` chooses the decoration. `on_press` makes the marker a button,
/// or a link with `MarkerVariant::Link`.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact_ui_basic as basic;
///
/// fn day() -> impl IntoView {
///     basic::marker("Today").variant(basic::MarkerVariant::Separator)
/// }
/// ```
#[component]
pub fn marker(
    content: View,
    icon: Option<View>,
    end: Option<View>,
    on_press: Option<Callback<()>>,
    #[caller] caller: Caller,
) -> impl Element {
    let variant = caller.variants().get::<MarkerVariant>().unwrap_or_default();
    let separated = variant == MarkerVariant::Separator;
    let pressable = on_press.is_some();
    let grows = end.is_some();
    let content = row(content).style(
        style()
            .min_width(0.0)
            .align_items(Align::Center)
            .flex_grow(if grows { 1.0 } else { 0.0 })
            .flex_shrink(if separated { 0.0 } else { 1.0 }),
    );
    let root = node().base_style(move || marker_style(variant, pressable));
    let root = match on_press {
        Some(press) => root
            .role(if variant == MarkerVariant::Link {
                Role::Link
            } else {
                Role::Button
            })
            .focusable(true)
            .on_press(press),
        None => root,
    };
    root.child(separated.then(|| rule(4.0, 0.0)))
        .child(icon.map(|icon| sized_icon(icon, 14.0)))
        .child(content)
        .child(end.map(|icon| sized_icon(icon, 14.0)))
        .child(separated.then(|| rule(0.0, 4.0)))
}
