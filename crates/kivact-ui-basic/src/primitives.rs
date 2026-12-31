//! Role: Small Lyra primitives: label, separators, key groups, captions, crumb ellipsis.

use crate::color::BORDER;
use crate::recipe_parts::disabled;

use kivact::component;
use kivact::state::{IntoValue, Value};
use kivact::style::{Align, FlexDirection, Justify, pct, style, use_theme};
use kivact::view::{Element, NodeRef, Orientation, Role, View, icon, node, row, text};

/// A form label (label.tsx): 12 px text without leading, centered with its children.
///
/// A label showing `text_value`. With `.target(..)`, pressing the label
/// activates the target control as a click on it would.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::view::{NodeRef};
/// use kivact_ui_basic as basic;
///
/// fn email() -> impl IntoView {
///     let field = node_ref();
///     let value = signal(String::new());
///     column((
///         basic::label("Email").target(field),
///         text_input(value).label("Email").node_ref(field),
///     ))
///     .style(style().gap(8))
/// }
/// ```
#[component]
pub fn label(text_value: Value<String>, target: Option<NodeRef>) -> impl Element {
    let root = node()
        .style(move || {
            style()
                .flex_direction(FlexDirection::Row)
                .align_items(Align::Center)
                .gap(8)
                .font_size(12)
                .line_height(1.0)
                .disabled(disabled(&use_theme().get()))
        })
        .child(text(text_value));
    match target {
        // The label is a pointer-only forwarder: it has no role of its own.
        Some(target) => root
            .on_press(move || target.activate())
            .with_node(|root| root.role(Role::Generic)),
        None => root,
    }
}

/// A 1 px line in the border color (separator.tsx), with `Role::Separator`.
///
/// A horizontal separator that spans its container's width. Draw a vertical
/// line that stretches across the parent row's height with
/// `.orientation(Orientation::Vertical)`; horizontal is the default.
#[component]
pub fn separator(orientation: Option<Value<Orientation>>) -> impl Element {
    let orientation = orientation.unwrap_or_else(|| Orientation::Horizontal.into_value());
    node()
        .with_node(|root| root.role(Role::Separator))
        .orientation(orientation)
        .base_style(move || {
            let s = style().flex_shrink(0.0).background(BORDER);
            if orientation.get() == Orientation::Vertical {
                s.width(1).align_self(Align::Stretch)
            } else {
                s.height(1).width(pct(100))
            }
        })
}

/// Key caps of `kivact::ui::kbd` shown together, such as a shortcut
/// (kbd.tsx `KbdGroup`).
#[component]
pub fn kbd_group(children: View) -> impl Element {
    row(children).style(style().align_items(Align::Center).gap(4))
}

/// The "…" that stands for hidden crumbs in the `item` slot of a
/// `kivact::ui::breadcrumb`, read as the `basic.breadcrumb.more` message
/// ("More").
#[component]
pub fn breadcrumb_ellipsis() -> impl Element {
    node()
        .role(Role::Text)
        .name(kivact::i18n::message("basic.breadcrumb.more", "More"))
        .style(
            style()
                .size(20, 20)
                .flex_shrink(0.0)
                .flex_direction(FlexDirection::Row)
                .align_items(Align::Center)
                .justify_content(Justify::Center),
        )
        .child(icon("ellipsis"))
}
