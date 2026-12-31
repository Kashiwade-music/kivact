# Indicators and keyboard shortcuts

[日本語](../../jp/how-to-guide/indicators.md)

Use the standard indicators with any kit theme. Their recipes receive the same semantic data; kit variants select their appearance.

```rust,no_run
use kivact::prelude::*;
use kivact::interaction::Tone;
use kivact::ui::{self, ControlSize, SkeletonShape};
use kivact::view::Modifiers;

#[component]
fn indicators() -> impl Element {
    column((
        ui::badge("Ready").tone(Tone::Success),
        ui::avatar("Ada Lovelace").size(ControlSize::Small)
            .status(Some(Tone::Success)),
        ui::avatar_group((ui::avatar("Ada"), ui::avatar("Grace"))).max(1),
        ui::skeleton().lines(3).shape(SkeletonShape::Text),
        ui::spinner().size(ControlSize::Small),
        ui::kbd("mod+K"),
        ui::kbd_combo(vec![Key::Char('K')])
            .modifiers(move || Modifiers { meta: true, ..Modifiers::default() }),
    ))
}
```

`Avatar::src` and `fallback_src` accept reactive optional assets. While an image loads, or if decoding fails, initials remain available. The image node owns loading status; replacing its source retries naturally. `shape` chooses Circle, Rounded or Square. `status` supplies semantic presence and its accessible label; `status_icon` puts an icon in its dot, and `status_content` supplies a custom overlay. `initials(text)` replaces the initials made from the name. Use `on_press` for a button, and `on_press` with `.role(Role::Link)` for a link action. `name_tooltip(show)` shows or hides the avatar's name in a tooltip; without it the theme decides (`AvatarTheme`'s `name_tooltip` setting, off by default). Wrap a trigger in `ui::tooltip(text, trigger)` for other tooltip text. A group's maximum is reactive; arrow navigation belongs to the shared roving focus implementation.

Skeletons are decorative. Reduced motion pauses their clock and leaves them still. Spinners expose a status named by the `spinner.loading` message and use one animation. `label_content` adds visible content; `.name(...)` changes the accessible label. The default loading content of `async_view` uses this same spinner.

`kbd` accepts text and recognizes `mod`. `kbd_combo` accepts reactive logical keys; `.modifiers(...)` adds a chord's modifiers. `meta` uses `Capabilities.command_key`, so the host chooses Command or Ctrl. Physical Ctrl remains Ctrl. No compile-target OS test selects the symbol. `kbd_key(label)` is one cap with exactly that text; `.icon(..)` adds an icon and `.hide_label(true)` leaves only the icon to see.

Set the `indicators` theme variables for timing and placeholder metrics. `kivact::ui::theme` provides `BadgeTheme`, `AvatarTheme`, `AvatarGroupTheme`, `SkeletonTheme`, `SpinnerTheme` and `KbdTheme`. A theme wraps a part's existing recipe through its table, such as `theme.with(BadgeTheme::default().root(..))`. Caller styles override the defaults.

## Moving existing kit options

| Existing kit option | Standard composition |
| --- | --- |
| Basic badge variant/icon/trailing_icon/on_press | `badge.variant/icon/end/on_press` |
| Pop badge hue, Dot, Count, Slant; Game Solid/Outline/Dot; Soft semantic/decorative colors | Kit `Variant` values consumed by badge recipes; semantic colors use `tone` |
| Basic avatar image, badge and group count | `src`, `status_content`, `avatar_group.max` or a custom child |
| Pop avatar hue/halo/online; Game color/online | Kit variants and recipes; `status` carries presence |
| Kit avatar sizes, including arbitrary pixels | `ControlSize`, caller size styles, or a theme recipe |
| Soft avatar fallback photo, shape, alt, tooltip, press/open and custom status | `fallback_src`, `shape`, `.name`, attached tooltip, `on_press/on_open`, `status_content` |
| Soft group shared size/shape/label and overflow label | Configure children and the group `.name`; use `max` or a custom overflow child |
| Basic/Pop/Game skeleton rows | `lines` |
| Soft skeleton radius/index | `shape`, recipe variants and `index` stagger |
| Pop dots loader; Soft spinner shade/ink | Kit spinner variants and recipes |
| Soft spinner name, text label and arbitrary label view | `.name`, `label_content(text(...))`, `label_content` |
| Basic kbd group, Soft parsed shortcut | Parsed `kbd`, typed `kbd_combo`, or single `kbd_key` caps |

Creative's `KeyGlyph` paints editor keyframe markers and remains a domain type; it is unrelated to keyboard shortcuts.

The `reduced_period` setting of `SpinnerTheme` optionally keeps the spinner moving at a slower essential cycle under reduced motion. `None` retains decorative pausing. A supplied cycle responds to live preference changes by replacing the glyph animation owner, keeping the status node and label stable.

`kbd("mod+shift+p")` and typed `kbd_combo` both normalize shortcuts into individual key caps. The `mod` key follows `Capabilities.command_key`; spoken names use localized full key labels while caps show the keyboard glyph. Aliases include command/cmd, control/ctrl, return/enter, esc/escape, arrows, and `plus` for a literal plus cap. Themes style the borderless row through `KbdTheme::root` and each `KbdKeyState` through `KbdTheme::key`. Localize `kbd.key.*` and `kbd.separator` through the message catalog.

The `transition` setting of `SkeletonTheme` optionally overrides the base skeleton tween. The component adds the configured initial/index stagger delay and alternating repetition, keeping one `Animated` value and the reduced-motion pause policy.

`avatar_group(children).size(size)` sizes all its avatars and the disc with the count. `.overlap(pixels)` overrides the default overlap reactively and follows reading direction. `.total(total)` describes a partially loaded group; `.overflow_content(|count| view)` receives the actual omitted-count source so a custom labelled button can open the full list without fake members. Avatar initials preserve the first and last meaningful name glyphs, including joined emoji and combining marks.

The `AvatarTheme`'s `status_content` part anchors an actual custom-status wrapper at the bottom/end of its avatar and receives the same `AvatarState`. The wrapper adds no semantic status or copied label; supplied content retains its own semantics. The default omitted-count image is localized by `avatar_group.overflow` (`{count} more`).
