# Show feedback and group related controls

[日本語](../../jp/how-to-guide/feedback.md)

Use `kivact::ui` for empty states, alerts, cards, and input groups. The installed theme supplies each component's recipes. Root `Element` modifiers, including `.name(..)` and `.style(..)`, remain available.

```rust,no_run
use kivact::prelude::*;
use kivact::ui::{self, AlertVariant, ControlSize};

#[component]
fn feedback() -> impl Element {
    let chosen = signal(false);
    column((
        ui::empty_state("No projects")
            .description("Create a project to get started.")
            .actions(ui::button("Create project"))
            .announce(true),
        ui::alert("Connection interrupted")
            .description("Your changes are stored locally.")
            .variant(AlertVariant::Banner)
            .on_dismiss(|| {}),
        ui::card(text("Local workspace"))
            .header(text("Project"))
            .footer(text("Available offline"))
            .name("Local workspace")
            .selected(chosen),
        ui::input_group((
            ui::input_addon("https://"),
            ui::text_input(signal(String::new())).label("Host"),
        ))
        .label("Website")
        .size(ControlSize::Large),
    ))
}
```

An empty state's `.icon(..)` and `.actions(..)` accept views built once. `.icon(..)` stands in the theme's icon box, and `.media(..)` in its place is any view, such as an avatar. `.description_content(..)` draws a view, with a link for example, in place of the description. Its title is a heading; `.heading_level(..)` takes a constant or reactive `u8`, clamped to 1–6. `.announce(true)` opts into one polite announcement per mount. Later title or description updates remain visible without another announcement.

With an empty title an alert shows only its description, which then names it. An alert exposes `Role::Alert` and an assertive live region. Showing one does not move focus, and it remains until the application removes it or the user dismisses it. `.tone(..)` takes a constant or reactive semantic tone. Use `.icon(..)` and `.actions(..)` for custom content, `.dismissible(..)` for a reactive dismiss control, `.dismiss_label(..)` for its accessible name, and `.on_dismiss(..)` to receive dismissal. Dismissal restores the previous outside focus through core focus restoration before invoking the callback. `AlertVariant::Banner` selects the full-width structural presentation.

For optional details, `.content(|| view)` rebuilds the details on each expansion. `.collapsible(..)` enables the disclosure control, and `.open(binding)` connects expansion to application state. Without `.collapsible(true)`, details stay visible.

Cards take content as their required argument, then optional `.header(..)`, `.media(..)`, and `.footer(..)` slots. `.on_press(..)` makes a card a keyboard-accessible button; `.selected(binding)` makes it a checkbox. Give interactive cards an accessible `.name(..)` and use `.disabled(..)` when activation is unavailable.

`input_group(children)` takes the children, built or as a closure that builds them; a closure runs once inside the group's `.size(..)`, so explicit sizes on a child still win. `.start(..)` and `.end(..)` add inline adornments; `.block_start(..)` and `.block_end(..)` add regions above and below. `input_addon(text)` supplies noninteractive text. `.label(..)` or a `field` around the group names its input.

## Choose the right feedback behavior

Use an empty state for a quiet explanation of missing content and an alert for a
message that needs attention. Use `.announce(true)` to announce an empty state once
after a screen change, or `.announce_changes(true)` when the same screen should
announce each changed result, such as search results. Keep the message concise.

`empty_state(title).announce_changes(true)` announces changes to the normalized
message. It skips the initial render, announces a late mount or a change while
visible, and allows the message to be announced again after the empty state has
been hidden. An actual live-region ancestor suppresses duplicates. You do not
need to repeat the same message from your own effect.

A card with `.on_press(..)` acts as a button; a card with `.selected(binding)` acts
as a checkbox. Keep the click destination or selection in application state.
Decorative media remains a view passed to `.media(..)`; ordinary content is the
required `card(content)` argument.

## Customize the look

Use a kit's `.variant(..)` for its color, spacing, density, shadow or media frame
choices, or apply ordinary `.style(..)`. Interaction and announcements stay with
the standard components. Keep custom actions as real named controls.

Card recipes read `state.input()`, the `PartState` of the actual button or
checkbox part (`None` for an ordinary card); `state.action` tells a plain,
pressable and selectable card apart. The `overlay` recipe draws a
noninteractive decorative node above the content. Its bounds follow the laid-out
card root, and the theme defines clipping and corner shape.

Alert `header`, `message` and `controls` recipes draw real wrappers around the
existing icon, title and description, and action, disclosure and dismiss slots.
They default to `Display::Contents`, so they add no box unless the recipe asks for
one. Decide their look from the same `AlertState`.

`AlertState::has_content()` reports whether the content slot exists, independent of
whether the alert is collapsible; `AlertState::expansion()` tells whether it can
collapse and is open. The standard disclosure control attaches the
standard tooltip to its actual target; translate its name and hint with the
`alert.expand` and `alert.collapse` messages.
