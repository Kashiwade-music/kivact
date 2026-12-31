# Choose keyed suggestions

[日本語](../../jp/how-to-guide/keyed-suggestions.md)

`kivact::ui::combobox(items, selected)` edits one `Option<K>` or several `Vec<K>` keys. `.label(..)` names the editor. Typing filters option labels; arrows highlight enabled suggestions, Enter chooses, and Escape dismisses without changing the choice. Native text editing keys continue to edit the text.

```rust,no_run
use kivact::prelude::*;
use kivact::ui::{combobox, ComboboxLayout, SelectPresentation};

#[component]
fn pickers() -> impl Element {
    let one = signal(None::<&str>);
    let many = signal(Vec::<&str>::new());
    let options = vec![ListItem::new("red", "Red"), ListItem::new("green", "Green")];
    column((
        combobox(options.clone(), many)
            .label("Colors")
            .layout(ComboboxLayout::chips())
            .exclude_selected(true),
        select(options, one).label("Color").presentation(SelectPresentation::Adaptive),
    ))
}
```

`ComboboxLayout::chips()` adds removable chosen labels; Backspace in an empty editor removes the last choice, and each remove button takes the focus. `ComboboxLayout::Chips { removable: false, .. }` leaves the buttons out. `.exclude_selected(true)` hides chosen suggestions, providing a tokenizer over the same selection. Labels needed by selected keys survive changing suggestion sources.

Use `.query(binding)` to control the editor text and `.free_text(true)` to keep arbitrary text when suggestions close. Keyed selection and free text remain separate values. `ComboboxLayout::Inline` keeps the list visible under the editor instead of in a popup, `ComboboxLayout::trigger()` puts the editor over the list in the popup of a trigger, and `toggle: false` in `ComboboxLayout::Field` leaves out the button that opens the list. `.open(binding)` controls popup visibility.

`.search(|query| async move { ... })` supplies asynchronous suggestions returning `kivact::Result<Vec<ListItem<K>>>`. `.debounce(Duration)` defaults to 150 ms for typing; opening fetches immediately. A changed query or a closed popup cancels the previous request. `.filter(|query, label| ...)` replaces local matching; `.placeholder`, `.empty_text` and `.clearable` configure the editor.

A select takes `.presentation(SelectPresentation::BottomSheet)` for touch input, and a combobox the same as the `presentation` of its `Field` or `Chips` layout; use `Adaptive` to follow host touch capabilities. Keyboard and mouse retain the anchored popup. The sheet uses the same selection and returns focus to the trigger after dismissal.

Themes supply the combobox theme variables and `ComboboxTheme`. Its recipes cover `frame`, `input`, `start`, `action`, `surface`, `list`, `chip`, `remove` and `empty`; the rows are drawn by `SelectTheme`. Apply `.variant(...)` for a theme-specific look.

For a chooser with your own trigger content, give `select` the view that shows the value with `.value(view)`; it keeps the select's surface, keys and recipes. `.presentation(...)` selects the touch surface and `.open(binding)` makes visibility caller-owned. Keep search and chosen-value signals outside that view to preserve them across popup and drawer openings.

Multiple-choice UI transactions announce accepted additions, removals, and clearing in a polite live region. Rejected selection writes produce no announcement. Override `combobox.token_added`, `combobox.token_removed`, and `combobox.all_removed` through the application message catalog.
