//! Role: The link component: a pressable line of text.

use crate::layer::{with_base_recipe_style, with_recipe_style};
use crate::link::look::{LinkState, LinkTheme, LinkUnderline};
use kivact_core::custom::{Caller, part};
use kivact_core::i18n::message;
use kivact_core::state::{Value, memo};
use kivact_core::style::{style, use_theme};
use kivact_core::view::{Handled, Key, Node, Role, icon as icon_view, row, show, text};
use kivact_macros::component;

/// A link in a line of its own or beside other text, named by its `label`.
///
/// `on_press` says what it does: open a page of the app or a page in the
/// browser. A click and Enter activate it, Space does not, as on the web. Without an `on_press` it is text with the look of a link.
/// `external(true)` marks a link that leaves the app: an icon follows the
/// label, and its name says so (`external_label`, otherwise the message
/// `link.external`). `underline` chooses when it is underlined.
///
/// The link takes the font around it; change it with `.style(..)`. A link
/// that is one of several pages marks the page the user is on with
/// `.current_item(Some(CurrentItem::Page))`. For links inside a sentence
/// that wraps, use [`link_text`](crate::link_text).
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::{LinkUnderline, link};
///
/// fn sign_in(page: Signal<&'static str>) -> impl IntoView {
///     row((
///         link("Forgot your password?")
///             .underline(LinkUnderline::Hover)
///             .on_press(move || page.set("reset")),
///         link("Status page").external(true).on_press(|| println!("opened")),
///     ))
/// }
/// ```
#[component]
pub fn link(
    label: Value<String>,
    underline: Option<Value<LinkUnderline>>,
    #[prop(default = false)] external: Value<bool>,
    external_label: Option<Value<String>>,
    #[caller] caller: Caller,
) -> impl Element {
    let variants = caller.variants();
    let pressable = caller.has_press();
    let part = part(|input| input);
    let input = part.state();
    let state = memo(move || LinkState {
        input: input.get(),
        underline: underline.map(|underline| underline.get()),
        pressable,
    });
    let suffix =
        external_label.unwrap_or_else(|| message("link.external", "(opens outside the app)"));
    let name = memo(move || {
        if external.get() {
            format!("{} {}", label.get(), suffix.get())
        } else {
            label.get()
        }
    });
    let mark = {
        let variants = variants.clone();
        let theme = use_theme();
        let mark = memo(move || {
            theme.with(|theme| theme.ext::<LinkTheme>().external_icon_value().clone())
        });
        show(
            move || external.get() && mark.get().is_some(),
            move || {
                with_recipe_style(
                    row(mark.get_untracked().map(icon_view)),
                    |r: &LinkTheme| r.icon_recipe(),
                    &variants,
                    move || state.get(),
                )
            },
        )
    };
    with_base_recipe_style(
        pressable_link(node_with(part), pressable),
        |r: &LinkTheme| r.root_recipe(),
        &variants,
        move || state.get(),
    )
    .name(name)
    .child((text(label).style(style().min_width(0)), mark))
}

fn node_with(part: kivact_core::custom::Part<kivact_core::custom::PartState>) -> Node {
    kivact_core::view::node().part(part)
}

/// `root` as a link that takes the focus, when a press does something.
pub(super) fn pressable_link(root: Node, pressable: bool) -> Node {
    if !pressable {
        return root;
    }
    root.role(Role::Link).focusable(true).on_key(|event| {
        // Only Enter activates a link.
        if event.key() == Key::Space {
            Handled::Yes
        } else {
            Handled::No
        }
    })
}
