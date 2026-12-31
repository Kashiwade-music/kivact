//! Role: The kbd component: keyboard keys and key combinations.

use super::labels;
use crate::kbd::look::{KbdTheme, OnTooltip};
use crate::layer::{with_base_recipe_style, with_recipe_style};
use crate::theme::KbdKeyState;
use kivact_core::custom::Caller;
use kivact_core::platform::capabilities;
use kivact_core::state::{IntoValue, Value, try_use_context};
use kivact_core::view::{
    IntoView, Key, Modifiers, Node, Role, Variants, View, for_index, node, row, text,
};
use kivact_macros::component;

/// A shortcut written as text, such as `"mod+S"`: each key between the `+`
/// signs is one key cap, shown with the sign and the name the platform gives
/// it. [`kbd_key`] is one cap with exactly the text you write.
#[component]
pub fn kbd(keys: Value<String>, #[caller] caller: Caller) -> impl Element {
    let variants = caller.variants();
    let names = labels::KeyNames::new();
    let platform = capabilities();
    let caps = (move || {
        keys.get()
            .split('+')
            .map(str::trim)
            .filter(|key| !key.is_empty())
            .map(|key| names.literal(key, platform.get().command_key))
            .collect::<Vec<_>>()
    })
    .into_value();
    render(row(()).role(Role::Image), caps, variants)
}

/// A chord of typed keys. `modifiers` are the chord's physical modifiers;
/// `meta` displays the platform command key from its capabilities.
#[component]
pub fn kbd_combo(
    keys: Value<Vec<Key>>,
    #[prop(default = Modifiers::default())] modifiers: Value<Modifiers>,
    #[caller] caller: Caller,
) -> impl Element {
    let variants = caller.variants();
    let names = labels::KeyNames::new();
    let platform = capabilities();
    let caps = (move || {
        let command = platform.get().command_key;
        let modifiers = modifiers.get();
        let mut caps = Vec::new();
        for (enabled, key) in [
            (modifiers.ctrl, "ctrl"),
            (modifiers.meta, "mod"),
            (modifiers.alt, "alt"),
            (modifiers.shift, "shift"),
        ] {
            if enabled {
                caps.push(names.literal(key, command));
            }
        }
        caps.extend(keys.get().into_iter().map(|key| names.typed(key, command)));
        caps
    })
    .into_value();
    render(row(()).role(Role::Image), caps, variants)
}

/// One key cap that shows `label` as it is written, such as `"Ctrl"` or
/// `"Ctrl + B"`, with an optional `icon` before it. `hide_label(true)` shows
/// only the icon, and the label is still read. [`kbd`] makes the caps of a
/// whole shortcut.
#[component]
pub fn kbd_key(
    label: Value<String>,
    icon: Option<View>,
    #[prop(default = false)] hide_label: Value<bool>,
    #[caller] caller: Caller,
) -> impl Element {
    crate::control_scope::join_adornment_as_kbd();
    let shown = text(label).hidden(move || hide_label.get());
    let name = (move || labels::KeyName {
        glyph: label.get(),
        label: label.get(),
    })
    .into_value();
    key_cap(icon, shown, &caller.variants(), name)
        .role(Role::Image)
        .name(label)
}

fn key_cap(
    icon: Option<View>,
    shown: impl IntoView,
    variants: &Variants,
    name: Value<labels::KeyName>,
) -> Node {
    let on_tooltip = try_use_context::<OnTooltip>().is_some();
    let state = move || {
        let labels::KeyName { glyph, label } = name.get();
        KbdKeyState {
            glyph,
            label,
            on_tooltip,
        }
    };
    let icon = icon.map(|icon| {
        with_recipe_style(
            node().child(icon),
            |r: &KbdTheme| r.icon_recipe(),
            variants,
            state,
        )
    });
    with_base_recipe_style(
        row((icon, shown)),
        |r: &KbdTheme| r.key_recipe(),
        variants,
        state,
    )
}

fn render(root: Node, caps: Value<Vec<labels::KeyName>>, variants: Variants) -> Node {
    crate::control_scope::join_adornment_as_kbd();
    let separator = kivact_core::i18n::message("kbd.separator", " + ");
    with_base_recipe_style(
        root.name(move || {
            caps.get()
                .into_iter()
                .map(|cap| cap.label)
                .collect::<Vec<_>>()
                .join(&separator.get())
        }),
        |r: &KbdTheme| r.root_recipe(),
        &variants,
        || (),
    )
    .child(for_index(
        move || caps.get(),
        move |_, cap| {
            let name = (move || cap.get()).into_value();
            key_cap(None, text(move || cap.get().glyph), &variants, name)
        },
    ))
}
