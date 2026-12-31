//! Catalog page of Input: alone, in a field, the input types, beside controls and in a form.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::style::Track;
use kivact::ui::{date_input, file_input, time_input};
use kivact::view::InputPurpose;
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("input", "Input", "Components", include_str!("input.rs"))
        .description("A field for one line of text. It is the standard kivact::ui::text_input in the Lyra look; the caller's signal holds the value.")
        .usage("use kivact::prelude::*;\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "basic",
            "Basic",
            "Pass a signal, a label (the accessible name) and a placeholder. The input fills the width it is given.",
            basic,
        ))
        .example(Example::new(
            "invalid",
            "Invalid",
            "invalid draws the border and the ring in the destructive color, and assistive technology hears that the value is invalid.",
            invalid,
        ))
        .example(Example::new(
            "label",
            "With Label",
            "In a field the label of the field names the input.",
            with_label,
        ))
        .example(Example::new(
            "description",
            "With Description",
            "hint on the field adds a description.",
            with_description,
        ))
        .example(Example::new(
            "disabled",
            "Disabled",
            "A disabled input is drawn faint and cannot be edited.",
            disabled,
        ))
        .example(Example::new(
            "types",
            "Input Types",
            "purpose chooses the keyboard and hides a password. A date and a time have components of their own, and file_input opens the file dialog of the system and writes the path of the chosen file.",
            input_types,
        ))
        .example(Example::new(
            "with-select",
            "With Select",
            "flex_grow with a flex_basis of 0 gives the input the rest of the row.",
            with_select,
        ))
        .example(Example::new(
            "with-button",
            "With Button",
            "An input and a button side by side.",
            with_button,
        ))
        .example(Example::new(
            "with-native-select",
            "With Native Select",
            "The same row with native_select.",
            with_native_select,
        ))
        .example(Example::new(
            "form",
            "Form",
            "field_group stacks the fields of a form.",
            form,
        ))
}

// example: basic
fn basic() -> impl IntoView {
    text_input(signal(String::new()))
        .label("Email")
        .purpose(InputPurpose::Email)
        .placeholder("Email")
}
// end example

// example: invalid
fn invalid() -> impl IntoView {
    text_input(signal(String::new()))
        .label("Name")
        .placeholder("Error")
        .invalid(true)
}
// end example

// example: label
fn with_label() -> impl IntoView {
    field(
        "Email",
        text_input(signal(String::new()))
            .purpose(InputPurpose::Email)
            .placeholder("name@example.com"),
    )
}
// end example

// example: description
fn with_description() -> impl IntoView {
    field(
        "Username",
        text_input(signal(String::new())).placeholder("Enter your username"),
    )
    .hint("Choose a unique username for your account.")
}
// end example

// example: disabled
fn disabled() -> impl IntoView {
    field(
        "Email",
        text_input(signal(String::new()))
            .placeholder("Email")
            .disabled(true),
    )
}
// end example

// example: types
fn input_types() -> impl IntoView {
    let typed = |label: &'static str, purpose, placeholder: &'static str| {
        field(
            label,
            text_input(signal(String::new()))
                .purpose(purpose)
                .placeholder(placeholder),
        )
    };
    column((
        typed("Password", InputPurpose::Password, "Password"),
        typed("Phone", InputPurpose::Phone, "+1 (555) 123-4567"),
        typed("URL", InputPurpose::Url, "https://example.com"),
        typed("Search", InputPurpose::Search, "Search"),
        typed("Number", InputPurpose::Number, "123"),
        field("Date", date_input(signal(None))),
        field("Time", time_input(signal(None))),
        field("File", file_input(signal(None))),
    ))
    .style(style().gap(24).width(pct(100)))
}
// end example

// example: with-select
fn with_select() -> impl IntoView {
    let currencies = vec![
        ListItem::new("usd", "USD"),
        ListItem::new("eur", "EUR"),
        ListItem::new("gbp", "GBP"),
    ];
    row((
        text_input(signal(String::new()))
            .label("Amount")
            .placeholder("Enter amount")
            .style(style().flex_grow(1).flex_basis(0)),
        select(currencies, signal(Some("usd")))
            .label("Currency")
            .style(style().width(128)),
    ))
    .style(style().width(pct(100)).gap(8))
}
// end example

// example: with-button
fn with_button() -> impl IntoView {
    row((
        text_input(signal(String::new()))
            .label("Search")
            .purpose(InputPurpose::Search)
            .placeholder("Search...")
            .style(style().flex_grow(1).flex_basis(0)),
        button("Search"),
    ))
    .style(style().width(pct(100)).gap(8))
}
// end example

// example: with-native-select
fn with_native_select() -> impl IntoView {
    let codes = vec![
        ListItem::new("+1", "+1"),
        ListItem::new("+44", "+44"),
        ListItem::new("+46", "+46"),
    ];
    row((
        text_input(signal(String::new()))
            .label("Phone")
            .purpose(InputPurpose::Phone)
            .placeholder("(555) 123-4567")
            .style(style().flex_grow(1).flex_basis(0)),
        basic::native_select(codes, signal(Some("+1"))).name("Country code"),
    ))
    .style(style().width(pct(100)).gap(8))
}
// end example

// example: form
fn form() -> impl IntoView {
    let countries = vec![
        ListItem::new("us", "United States"),
        ListItem::new("uk", "United Kingdom"),
        ListItem::new("ca", "Canada"),
    ];
    let phone = field(
        "Phone",
        text_input(signal(String::new()))
            .purpose(InputPurpose::Phone)
            .placeholder("+1 (555) 123-4567"),
    );
    let country = field("Country", select(countries, signal(Some("us"))));
    basic::field_group((
        field(
            "Name",
            text_input(signal(String::new())).placeholder("John Doe"),
        ),
        field(
            "Email",
            text_input(signal(String::new()))
                .purpose(InputPurpose::Email)
                .placeholder("john@example.com"),
        )
        .hint("We'll never share your email with anyone."),
        grid((phone, country)).style(
            style()
                .grid_template_columns((Track::fr(1), Track::fr(1)))
                .gap(16),
        ),
        field(
            "Address",
            text_input(signal(String::new())).placeholder("123 Main St"),
        ),
        row((
            button("Cancel").variant(ButtonVariant::Outline),
            button("Submit"),
        ))
        .style(style().gap(8)),
    ))
}
// end example
