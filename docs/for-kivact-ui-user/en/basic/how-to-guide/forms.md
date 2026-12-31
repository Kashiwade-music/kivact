# Build forms: fields, validation, pickers and one-time codes

[日本語](../../../jp/basic/how-to-guide/forms.md)

This guide shows how to build forms with the kit: label and validate a field, group fields, add icons and buttons to an input, and use the pickers (combobox, date picker and calendar) and the kit's one-time code. It assumes you have done the [tutorial](../getting-started/README.md).

The plain controls (`text_input`, `text_area`, `checkbox`, `switch`, `radio_group`, `select`, `slider`) are standard components; the theme gives them the Lyra look. Every control edits a signal that you own. The form is "submitted" when your own code reads those signals, usually in a button's `on_press`.

## Label a field and validate it

`field(label, control)` pairs a visible label with a control. `.hint(..)` adds help text under it and `.error(..)` shows a message while its value is `Some`. `.errors(..)` takes several messages: they are a bulleted list, each message once. Compute the error from your signals with a `memo`:

```rust,no_run
use kivact::prelude::*;

#[component]
fn email_field() -> impl Element {
    let email = signal(String::from("ada@"));
    let error = memo(move || {
        let email = email.get();
        (!email.contains("@example.com")).then(|| "Use an @example.com address.".to_string())
    });
    field("Email", text_input(email))
        .hint("We never share it.")
        .error(error)
        .style(style().width(320))
}
```

While the error is `Some`, the label turns red, the control is marked invalid and the message is announced as an alert. The label is the control's accessible name, so write the same word in both places (`field("Email", text_input(..))`), and pressing the label focuses or toggles the control.

To block a submit, derive a `can_submit` memo from the same signals and use it for the button:

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn sign_up() -> impl Element {
    let email = signal(String::new());
    let accepted = signal(false);
    let created = signal(false);
    let error = memo(move || {
        let email = email.get();
        (!email.is_empty() && !email.contains('@')).then(|| "Enter an email address.".to_string())
    });
    let ready = memo(move || !email.get().is_empty() && error.get().is_none() && accepted.get());
    basic::field_group((
        field("Email", text_input(email)).error(error),
        checkbox("I accept the terms", accepted),
        button("Create account")
            .disabled(move || !ready.get())
            .on_press(move || created.set(true)),
        basic::muted(move || {
            if created.get() {
                "Account created."
            } else {
                ""
            }
        }),
    ))
    .style(style().width(320))
}
```

## Group fields into sets

`basic::field_group((..))` stacks fields with the kit's spacing. `basic::field_set(..)` is a group with a legend and a description, and `basic::field_separator()` draws a rule between fields; give it `.text("Or")` to label the rule. Put the check boxes or the radio group of one question in `basic::choice_group(..)` inside the set, which brings them closer together. `.variant(basic::FieldLegendVariant::Label)` makes the legend as small as a label:

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn address() -> impl Element {
    let (name, city) = (signal(String::new()), signal(String::new()));
    basic::field_set(basic::field_group((
        field("Name", text_input(name)),
        basic::field_separator().text("Or"),
        field("City", text_input(city)).hint("Where you live."),
    )))
    .legend("Address")
    .description("Used to ship your order.")
    .style(style().width(320))
}
```

A control with a label of its own, like a switch, reads better beside its text. `FieldOrientation::Horizontal` makes the field a row, and the field shows the label instead of the control:

```rust,no_run
use kivact::prelude::*;
use kivact::ui::FieldOrientation;

#[component]
fn marketing() -> impl Element {
    let on = signal(true);
    field("Marketing emails", switch("Marketing emails", on))
        .hint("Receive news and offers.")
        .orientation(FieldOrientation::Horizontal)
        .style(style().width(420))
}
```

## Put icons, text and buttons inside an input

`kivact::ui::input_group(input)` puts an input and its addons in one shared border. Name it with `.label(..)` or put it in a `field`: the name is that of the input when the input has none of its own, and so are the hint, the error and the required mark of the field. `.start(..)` and `.end(..)` take a view, or a tuple of views; pressing an addon focuses the input. Use `kivact::ui::input_addon(..)` for plain text and an ordinary `button(..)` for an action: a button in an addon is extra small by default, so that it fits inside the border.

```rust,no_run
use kivact::prelude::*;

#[component]
fn search_and_copy() -> impl Element {
    let query = signal(String::new());
    let url = signal(String::from("https://example.com"));
    column((
        kivact::ui::input_group(text_input(query).placeholder("Search..."))
        .label("Search")
        .start(icon("search"))
        .end(kivact::ui::input_addon("12 results"))
        .style(style().width(320)),
        kivact::ui::input_group(text_input(url))
        .label("Link")
        .end(
            button("Copy")
                .variant(ButtonVariant::Ghost)
                .icon(icon("copy"))
                .on_press(|| {}),
        )
        .style(style().width(320)),
    ))
    .style(style().gap(12))
}
```

- `text_area(signal)` takes the place of the input for multi-line text, and `.block_start(..)` / `.block_end(..)` put an addon above or below it (a character counter, say). `.dividers(true)` draws a line between them and the text.
- `.invalid(true)` marks the whole group invalid.

## Pick one or several options from a long list

`kivact::ui::combobox(items, selected)` is a text box with a filtered list. The items are `ListItem`s. The selection type decides the mode: `signal(None)` (an `Option<K>`) picks one, `signal(Vec::new())` picks several; add `.layout(ComboboxLayout::chips())` to show removable chips. `ComboboxLayout::trigger()` puts the text box into the popup of a button, and `ComboboxLayout::Field { toggle: false, .. }` leaves the chevron out:

```rust,no_run
use kivact::prelude::*;

#[component]
fn frameworks() -> impl Element {
    let items = vec![
        ListItem::new("next", "Next.js"),
        ListItem::new("remix", "Remix"),
        ListItem::new("astro", "Astro"),
    ];
    let one = signal(None);
    let many = signal(vec!["next"]);
    column((
        kivact::ui::combobox(items.clone(), one)
            .placeholder("Select a framework")
            .name("Framework")
            .clearable(true)
            .style(style().width(260)),
        kivact::ui::combobox(items, many)
            .layout(kivact::ui::ComboboxLayout::chips())
            .placeholder("Add framework")
            .name("Frameworks")
            .style(style().width(360)),
    ))
    .style(style().gap(12))
}
```

- The name is set with `.name(..)`. Wrap the combobox in a `field` to show a visible label.
- `.empty_text("No frameworks found.")` replaces the text shown when the filter matches nothing; `.disabled(true)` turns it off.
- For short lists, the standard `select(items, signal).label("Language")` is simpler. `basic::native_select(items, signal)` is a select with the plain bordered look of a browser's.

## Pick a date or a date range

`kivact::ui::date_input(date).attach(button)` opens a calendar from your own button. The attached button owns its text, placeholder and format. `date_range_input` edits a range through the same pattern:

```rust,no_run
use kivact::i18n::{CalendarDate, DateRange};
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn dates() -> impl Element {
    let due = signal(Some(CalendarDate::new(2026, 10, 3)));
    let stay = signal(None::<DateRange>);
    column((
        kivact::ui::date_input(due)
            .presentation(kivact::ui::DatePresentation::Desktop)
            .attach(
                button(move || {
                    due.get().map_or_else(
                        || "Pick a due date".to_owned(),
                        |d| format!("{:04}/{:02}/{:02}", d.year(), d.month(), d.day()),
                    )
                })
                .name("Due date")
                .icon(icon("calendar"))
                .variant(kivact::ui::ButtonVariant::Outline)
                .style(style().width(280)),
            ),
        kivact::ui::date_range_input(stay)
            .presentation(kivact::ui::DatePresentation::Desktop)
            .calendar(|c| c.number_of_months(2))
            .attach(
                button("Choose stay")
                    .name("Stay")
                    .variant(kivact::ui::ButtonVariant::Outline)
                    .style(style().width(300)),
            ),
    ))
    .style(style().gap(12))
}
```

`.calendar(|c| ..)` configures the calendar in the popup. For a calendar that is always visible, use `kivact::ui::calendar(signal)` for either single-date or range signals. Both accept the same options:

```rust,no_run
use kivact::i18n::{CalendarMonth, Weekday};
use kivact::prelude::*;

#[component]
fn weekdays_only() -> impl Element {
    kivact::ui::calendar(signal(None::<kivact::i18n::CalendarDate>))
        .default_month(CalendarMonth::new(2026, 10))
        .week_start(Weekday::Monday)
        .disabled_dates(|d| matches!(d.weekday(), Weekday::Saturday | Weekday::Sunday))
        .caption(kivact::ui::CalendarCaption::Dropdown)
}
```

Month and weekday names and date formatting come from the active `Locale`. Calendar control labels use `calendar.*` messages. The trigger content can use `Locale::format_date` or an application formatter.

## Choose a file

`kivact::ui::file_input(signal)` looks like `<input type="file">`. Pressing it opens the file dialog of the system, and the path of the chosen file goes to your `Signal<Option<PathBuf>>`:

```rust,no_run
use kivact::prelude::*;
use kivact::ui::file_input;
use std::path::PathBuf;

#[component]
fn picture_field() -> impl Element {
    let picture = signal(None::<PathBuf>);
    column((
        field(
            "Picture",
            file_input(picture).filters([("Images", ["png", "jpg"])]),
        ),
        button("Remove")
            .disabled(move || picture.get().is_none())
            .on_press(move || picture.set(None)),
    ))
    .style(style().gap(12))
}
```

- The control shows the name of the file without its folder. Closing the dialog without a choice keeps the value; setting the signal to `None` clears it.
- `.filters(..)` names the kinds of files the dialog offers, each with its file extensions.
- `.button_label(..)` and `.placeholder(..)` replace "Choose File" and "No file chosen". For files dropped onto the window, or several at once, use `kivact::ui::dropzone`.

## Ask for a one-time code

`basic::input_otp(code, length)` shows one cell per character and edits a `String`. The user can type or paste the whole code:

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn verify() -> impl Element {
    let code = signal(String::new());
    let done = signal(String::new());
    column((
        basic::input_otp(code, 6usize)
            .label("Verification code")
            .groups(vec![3_usize, 3])
            .pattern(basic::OtpPattern::Digits)
            .on_complete(move |code: String| done.set(code)),
        basic::muted(move || format!("Entered: {}", done.get())),
    ))
    .style(style().gap(8))
}
```

`.groups(vec![3_usize, 3])` splits the cells with a separator (a line, or the view of `.separator(..)`), `.pattern(..)` limits the characters (`Digits` is the default, `Alphanumeric` lets letters in) and `.on_complete(..)` runs when the last cell is filled. In a `field(..)` the code takes the field's label and shows its error; elsewhere name it with `.label(..)`. Verification itself is yours.

## Ask one question at a time

`basic::questionnaire(steps, answers)` shows one step after another and writes the answers to the signal. A step has choices, a text box or both; one that is not `.required(true)` can be skipped. The number keys choose, and Enter goes on. Without `.content(..)` the parts stand in a column. With it you arrange them yourself, here in a card:

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn survey() -> impl Element {
    let answers = signal(Vec::new());
    let steps = vec![
        basic::QuestionnaireStep::new("How did you hear about us?")
            .choices([
                basic::QuestionnaireChoice::new("search", "Search"),
                basic::QuestionnaireChoice::new("friend", "A friend"),
            ])
            .required(true),
        basic::QuestionnaireStep::new("Anything else?").input("Your answer"),
    ];
    basic::questionnaire(steps, answers)
        .on_submit(|sheet: Vec<basic::QuestionnaireAnswer>| println!("{sheet:?}"))
        .content(|| {
            let question = basic::use_questionnaire();
            kivact::ui::card(basic::questionnaire_choices())
                .header(
                    basic::card_header(text(question.title()))
                        .description(question.description())
                        .action(basic::questionnaire_progress()),
                )
                .footer(basic::questionnaire_actions())
        })
}
```

`basic::questionnaire_actions()` holds the buttons `questionnaire_previous`, `questionnaire_skip`, `questionnaire_next` and `questionnaire_submit`. Place them one by one to change their labels or their order. `questionnaire_question` is the title with its choices, and `questionnaire_error` says why the user cannot go on.

## See also

- [Overlays](overlays.md): put a form into a dialog or a sheet.
- [Navigation](navigation.md): tabs and wizards between pages of fields.
- Rustdoc: `cargo doc -p kivact-ui-basic --open` for `field_set`, `choice_group`, `questionnaire` and `input_otp`; `cargo doc -p kivact-ui --open` for `combobox`, `date_input`, `calendar`, `field`, `input_group`, `select` and `text_input`.

A text control inside a group draws no border of its own; the group draws the focus and the invalid state for it.
