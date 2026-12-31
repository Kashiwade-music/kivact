//! Role: A button that copies a text and confirms it for a moment.

use crate::code_block::look::COPY_FEEDBACK_MS_VAR;
use crate::control_scope::control_disabled;
use kivact_core::custom::Caller;
use kivact_core::i18n::message;
use kivact_core::state::{Callback, Value, memo};
use kivact_core::style::{Icon, Position, style, use_theme};
use kivact_core::view::{Element, LiveRegion, Role, icon, node};
use kivact_interaction::use_copy_feedback;
use kivact_macros::component;
use std::time::Duration;

/// A ghost icon button that writes `value` to the clipboard.
///
/// It shows a check mark and says "Copied" for two seconds after each
/// successful copy. `.on_copy(..)` observes the request; the button takes the
/// control size around it, and `.disabled(..)` turns it off.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::copy_button;
///
/// fn api_key(key: Signal<String>) -> impl IntoView {
///     row((text(key), copy_button(key)))
/// }
/// ```
#[component]
pub fn copy_button(
    value: Value<String>,
    on_copy: Option<Callback<()>>,
    #[caller] caller: Caller,
) -> impl Element {
    let duration = use_theme().with(|theme| theme.get(&COPY_FEEDBACK_MS_VAR) as u64);
    let feedback = use_copy_feedback(Duration::from_millis(duration));
    let copied = feedback.is_copied();
    let copied_label = message("code_block.copied", "Copied");
    let copy_label = message("code_block.copy", "Copy");
    let label = memo(move || {
        if copied.get() {
            copied_label.get()
        } else {
            copy_label.get()
        }
    });
    let disabled = control_disabled(&caller);
    let control = crate::button(label)
        .variant(crate::ButtonVariant::Ghost)
        .icon(icon(move || {
            Icon::named(if copied.get() { "check" } else { "copy" })
        }))
        .hide_label(true)
        .disabled(move || disabled.is_some_and(|disabled| disabled.get()))
        .on_press(move || {
            feedback.copy(value.get_untracked());
            if let Some(on_copy) = on_copy {
                on_copy.call(());
            }
        });
    let status = node()
        .role(Role::Status)
        .live_region(LiveRegion::Polite)
        .name(move || {
            if copied.get() {
                copied_label.get()
            } else {
                String::new()
            }
        })
        .style(style().position(Position::Absolute).size(0, 0));
    node()
        .style(style().flex_shrink(0))
        .child((control, status))
}
