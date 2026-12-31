//! Role: The Lyra trace: what an assistant did, line by line, with details.

use crate::color::{BORDER, DESTRUCTIVE, FOREGROUND, MUTED_FOREGROUND};
use crate::recipe_parts::{sized_icon, theme_ring, tween};
use crate::variants::TraceStatus;
use kivact::component;
use kivact::custom::Caller;
use kivact::state::{Callback, Signal, Value, signal};
use kivact::style::{Align, Cursor, FlexDirection, Style, TransitionProp, pct, style, use_theme};
use kivact::view::{Node, Role, View, ViewFn, column, icon, node, text};

/// A stack of [`trace_line`]s with 8 px between them.
#[component]
pub fn trace(children: View) -> impl Element {
    column(children).style(style().width(pct(100)).min_width(0).gap(8))
}

/// `flex w-fit max-w-full min-w-0 items-center gap-2 text-xs
/// text-muted-foreground transition-colors`, with the states of a line that
/// can be pressed.
fn line_style(status: TraceStatus, pressable: bool) -> Style {
    let is_error = status == TraceStatus::Error;
    let line = style()
        .flex_direction(FlexDirection::Row)
        .align_items(Align::Center)
        .align_self(Align::Start)
        .gap(8.0)
        .max_width(pct(100.0))
        .min_width(0.0)
        .font_size(12.0)
        .line_height(16.0 / 12.0)
        .color(if is_error {
            DESTRUCTIVE
        } else {
            MUTED_FOREGROUND
        })
        .opacity(if status == TraceStatus::Pending {
            0.6
        } else {
            1.0
        })
        .transition(TransitionProp::TextColor, tween());
    if !pressable {
        return line;
    }
    line.cursor(Cursor::Pointer)
        .hover(style().color(if is_error { DESTRUCTIVE } else { FOREGROUND }))
        .focus_visible(theme_ring(&use_theme().get()))
}

/// The chevron after the title of a line with a detail; it points down while open.
fn chevron(open: Signal<bool>) -> Node {
    node()
        .style(move || {
            style()
                .size(14.0, 14.0)
                .flex_shrink(0.0)
                .margin_left(-4.0)
                .rotate(if open.get() { 90.0 } else { 0.0 })
                .transition(TransitionProp::Transform, tween())
        })
        .child(sized_icon(icon("chevron-right"), 14.0))
}

/// The detail under an open trace line: a muted column with a rule at its
/// left edge.
fn trace_detail() -> Style {
    style()
        .flex_direction(FlexDirection::Column)
        .min_width(0.0)
        .margin_top(8.0)
        .margin_bottom(4.0)
        .margin_left(6.0)
        .padding_left(15.0)
        .padding_right(4.0)
        .border_left(1.0, BORDER)
        .line_height(1.625)
        .color(MUTED_FOREGROUND)
}

/// One line of a [`trace`]: what was done, in small muted text.
///
/// `icon` stands before the title and `end` after it, both 14 px; the
/// element's `.description(..)` follows in fainter text (a duration, a count).
/// `status` shows work that is running, failed or waiting.
///
/// With `detail` the line opens and closes the view it builds, which hangs from
/// a rule below it; `open` is the state, closed by default. `on_press` makes a
/// line without a detail a button, for example to open a dialog.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact_ui_basic as basic;
///
/// fn steps() -> impl IntoView {
///     basic::trace((
///         basic::trace_line("Reading 3 files")
///             .icon(icon("file-text"))
///             .status(basic::TraceStatus::Running),
///         basic::trace_line("Thought for 4s").detail(|| text("Compare the two layouts.")),
///     ))
/// }
/// ```
#[component]
pub fn trace_line(
    title: Value<String>,
    icon: Option<View>,
    end: Option<View>,
    #[prop(default = TraceStatus::Done)] status: Value<TraceStatus>,
    detail: Option<ViewFn>,
    open: Option<Signal<bool>>,
    on_press: Option<Callback<()>>,
    #[caller] caller: Caller,
) -> impl Element {
    let pressable = detail.is_some() || on_press.is_some();
    let end = end.map(|icon| {
        node()
            .style(style().flex_shrink(0.0).margin_left(-4.0))
            .child(sized_icon(icon, 14.0))
    });
    let description = caller.description().map(|description| {
        text(description).style(
            style()
                .flex_shrink(0.0)
                .tabular_nums()
                .color(MUTED_FOREGROUND.with_alpha(0.7)),
        )
    });
    let line = node()
        .name(title)
        .base_style(move || line_style(status.get(), pressable))
        .child((
            icon.map(|icon| sized_icon(icon, 14.0)),
            crate::shimmer(title).active(move || status.get() == TraceStatus::Running),
            description,
            end,
        ));
    let Some(detail) = detail else {
        return node().child(match on_press {
            Some(press) => line.role(Role::Button).focusable(true).on_press(press),
            None => line,
        });
    };
    let open = open.unwrap_or_else(|| signal(false));
    node()
        .style(
            style()
                .flex_direction(FlexDirection::Column)
                .width(pct(100.0))
                .min_width(0.0),
        )
        .child(
            kivact::ui::disclosure(title, open, move || {
                column(detail.call(())).style(trace_detail())
            })
            .animated(true)
            .attach(line.child(chevron(open)))
            .into_view(),
        )
}
