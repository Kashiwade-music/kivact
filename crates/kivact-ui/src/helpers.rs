//! Role: Share text styles and the accessible-name check of standard controls.

use kivact_core::ErrorKind;
use kivact_core::custom::Owner;
use kivact_core::state::{Signal, Value, binding};
use kivact_core::style::{Style, TextOverflow, style};
use kivact_core::view::SurfacePlacement;
use std::panic::Location;

/// Report a focusable control that nothing names. Debug builds only; the
/// message names the constructor (`what`) and its call site (`at`).
pub(crate) fn report_unnamed(what: &str, at: &Location<'_>) {
    if cfg!(debug_assertions) {
        Owner::current().report(
            ErrorKind::Message,
            format!(
                "{what} at {at} has no accessible name: call .label(..) or put it in field(..)"
            ),
        );
    }
}

/// Report options of `what`, built at `at`, that the rest of its options make
/// useless. Debug builds only.
pub(crate) fn report_unused_options(what: &str, at: &Location<'_>, unused: &[&str]) {
    if cfg!(debug_assertions) && !unused.is_empty() {
        let unused = unused.join("; ");
        Owner::current().report(
            ErrorKind::Message,
            format!("{what} at {at} ignores options: {unused}"),
        );
    }
}

/// Report that `what`, built at `at`, stands at the same place of its `parent`
/// as another one: they are the rows of a dynamic list, which is one child.
/// Debug builds only.
pub(crate) fn report_shared_place(what: &str, parent: &str, at: &Location<'_>) {
    if cfg!(debug_assertions) {
        Owner::current().report(
            ErrorKind::Message,
            format!(
                "{what} at {at} shares its place in the {parent} with another one: a dynamic list \
                 is one child of it; give it a tuple or a Vec, built again in dynamic(..)"
            ),
        );
    }
}

/// `open`, read as false while `disabled` is on: a popup is not shown while
/// the control that opens it is disabled.
pub(crate) fn open_while_enabled(
    open: Signal<bool>,
    disabled: Option<Value<bool>>,
) -> Signal<bool> {
    match disabled {
        Some(disabled) => binding(
            move || open.get() && !disabled.get(),
            move |shown| open.set(shown),
        ),
        None => open,
    }
}

/// The text style of a control that shows one line: the text does not wrap
/// and ends in an ellipsis where it does not fit. It is the first style
/// layer of the control's root (a recipe may override it) and reaches the
/// label by inheritance.
pub(super) fn single_line_text() -> Style {
    style()
        .text_wrap(false)
        .text_overflow(TextOverflow::Ellipsis)
}

/// The style of a control's label node: it may shrink below its text's
/// width in a row, so a narrow control cuts the label.
pub(super) fn label_style() -> Style {
    style().min_width(0)
}

/// A control's visible label, left out while `hidden` reads true (the
/// control keeps its accessible name either way).
pub(super) fn visible_label(
    label: kivact_core::state::Value<String>,
    hidden: Option<kivact_core::state::Value<bool>>,
) -> kivact_core::view::View {
    use kivact_core::view::IntoView;
    let label = move || kivact_core::view::text(label).style(label_style());
    match hidden {
        None => label().into_view(),
        Some(hidden) => kivact_core::view::show(move || !hidden.get(), label).into_view(),
    }
}

/// The icon of an item, drawn while it has one (the name resolved in the
/// theme's icon set).
pub(super) fn item_icon(
    icon: impl Fn() -> Option<kivact_core::style::Icon> + 'static,
) -> kivact_core::view::View {
    use kivact_core::view::IntoView;
    kivact_core::view::dynamic(icon, |icon| icon.map(kivact_core::view::icon)).into_view()
}

/// An item's label over its description, the description styled by
/// `description` (left out while the item has none).
pub(super) fn label_and_description(
    label: impl Fn() -> String + 'static,
    description: impl Fn() -> Option<String> + 'static,
    styled: impl Fn(kivact_core::view::Node) -> kivact_core::view::Node + 'static,
) -> kivact_core::view::Node {
    let description = kivact_core::state::memo(description);
    kivact_core::view::column((
        kivact_core::view::text(label).style(label_style()),
        kivact_core::view::show(
            move || description.get().is_some(),
            move || {
                styled(kivact_core::view::text(move || {
                    description.get().unwrap_or_default()
                }))
            },
        ),
    ))
    .style(style().flex_grow(1).min_width(0))
}

/// The caller's placement of a popup, with what it leaves out from the theme's.
pub(crate) fn placement_over(
    own: Option<SurfacePlacement>,
    theme: SurfacePlacement,
) -> SurfacePlacement {
    match own {
        Some(own) => SurfacePlacement {
            side: own.side,
            align: own.align.or(theme.align),
            offset: own.offset.or(theme.offset),
            align_offset: own.align_offset.or(theme.align_offset),
        },
        None => theme,
    }
}
