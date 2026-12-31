//! Catalog page of Combobox: sides, groups, chips, a popup with its own field and custom rows.

use super::combobox_countries::COUNTRIES;
use catalog_shell::{Example, Page, PreviewAlign};
use kivact::interaction::use_toaster;
use kivact::prelude::*;
use kivact::ui::{
    ComboboxLayout, SelectPresentation, card, combobox, dialog_close, input_group, item_row,
};
use kivact::view::Placement;
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    let page = Page::new("combobox", "Combobox", "Components", include_str!("combobox.rs"))
        .description("A field that searches a list of options while the user types.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::combobox;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "basic",
            "Basic",
            "The list opens on a press or on typing, which filters it. The arrow keys and Enter choose; the focus stays in the field.",
            basic_combobox,
        ))
        .example(Example::new(
            "disabled",
            "Disabled",
            "A disabled combobox takes no input.",
            disabled,
        ))
        .example(
            Example::new("sides", "Sides", "placement opens the list on another side.", sides)
                .wide(),
        )
        .example(Example::new(
            "invalid",
            "Invalid",
            "invalid on the combobox, or on the field around it.",
            invalid,
        ))
        .example(Example::new(
            "clear",
            "With Clear Button",
            "clearable puts a button that drops the choice in place of the arrow.",
            with_clear,
        ))
        .example(Example::new(
            "auto-highlight",
            "With Auto Highlight",
            "auto_highlight makes the first match active, so Enter chooses it at once.",
            auto_highlight,
        ))
        .example(Example::new(
            "groups",
            "With Groups",
            "Options given the same with_group are listed under its heading.",
            with_groups,
        ))
        .example(Example::new(
            "separator",
            "With Groups and Separator",
            "separators draws a line between the groups.",
            with_separators,
        ))
        .example(Example::new(
            "large-list",
            "Large List (100 items)",
            "A long list scrolls.",
            large_list,
        ))
        .example(Example::new(
            "icon-addon",
            "With Icon Addon",
            "start puts a view before the text; align_offset moves the list under it.",
            icon_addon,
        ))
        .example(Example::new(
            "popup",
            "Combobox in Popup",
            "ComboboxLayout::trigger() draws a trigger like a select's and puts the field over the list.",
            in_popup,
        ));
    several_and_custom(page)
}

/// The examples in a form, with several choices and with custom rows.
fn several_and_custom(page: Page) -> Page {
    page.example(Example::new(
            "form",
            "Form with Combobox",
            "A field names the combobox. The choice is the form's data.",
            with_form,
        ))
        .example(Example::new(
            "multiple",
            "Combobox Multiple",
            "A signal of a Vec chooses several options. chips shows them in the field; Backspace removes the last one.",
            multiple,
        ))
        .example(Example::new(
            "multiple-disabled",
            "Combobox Multiple Disabled",
            "The chips of a disabled combobox cannot be removed.",
            multiple_disabled,
        ))
        .example(Example::new(
            "multiple-invalid",
            "Combobox Multiple Invalid",
            "The frame around the chips draws the error.",
            multiple_invalid,
        ))
        .example(Example::new(
            "no-remove",
            "Combobox Multiple (No Remove)",
            "removable(false) leaves the remove buttons out.",
            no_remove,
        ))
        .example(Example::new(
            "custom-items",
            "With Custom Item Rendering",
            "item draws the content of an option.",
            custom_items,
        ))
        .example(Example::new(
            "dialog",
            "Combobox in Dialog",
            "The list opens over the dialog.",
            in_dialog,
        ))
        .example(Example::new(
            "other-inputs",
            "With Other Inputs",
            "A combobox beside the other controls of the same width.",
            other_inputs,
        ))
        .example(Example::new(
            "disabled-items",
            "Disabled Items",
            "A disabled option is skipped by the keys and cannot be chosen.",
            disabled_items,
        ))
}

// example: basic
fn basic_combobox() -> impl IntoView {
    combobox(frameworks(), signal(None))
        .label("Framework")
        .placeholder("Select a framework")
        .empty_text("No items found.")
}

fn frameworks() -> Vec<ListItem<&'static str>> {
    ["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"]
        .map(|name| ListItem::new(name, name))
        .to_vec()
}
// end example

// example: disabled
fn disabled() -> impl IntoView {
    combobox(frameworks(), signal(None))
        .label("Framework")
        .placeholder("Select a framework")
        .empty_text("No items found.")
        .disabled(true)
}
// end example

// example: sides
fn sides() -> impl IntoView {
    let side = |name: &'static str, placement: Placement| {
        combobox(frameworks(), signal(None))
            .label(name)
            .placeholder(name)
            .empty_text("No items found.")
            .placement(placement)
            .style(style().width(128))
    };
    row((
        side("Inline Start", Placement::Start),
        side("Left", Placement::Start),
        side("Top", Placement::Above),
        side("Bottom", Placement::Below),
        side("Right", Placement::End),
        side("Inline End", Placement::End),
    ))
    .style(
        style()
            .width(pct(100))
            .flex_wrap(true)
            .justify_content(Justify::Center)
            .gap(8),
    )
}
// end example

// example: invalid
fn invalid() -> impl IntoView {
    column((
        combobox(frameworks(), signal(None))
            .label("Framework")
            .placeholder("Select a framework")
            .empty_text("No items found.")
            .invalid(true),
        field(
            "Framework",
            combobox(frameworks(), signal(None))
                .placeholder("Select a framework")
                .empty_text("No items found."),
        )
        .hint("Please select a valid framework.")
        .error(Some("This field is required.".to_owned())),
    ))
    .style(style().width(pct(100)).gap(16))
}
// end example

// example: clear
fn with_clear() -> impl IntoView {
    combobox(frameworks(), signal(Some("Next.js")))
        .label("Framework")
        .placeholder("Select a framework")
        .empty_text("No items found.")
        .clearable(true)
}
// end example

// example: auto-highlight
fn auto_highlight() -> impl IntoView {
    combobox(frameworks(), signal(None))
        .label("Framework")
        .placeholder("Select a framework")
        .empty_text("No items found.")
        .auto_highlight(true)
}
// end example

// example: groups
fn with_groups() -> impl IntoView {
    combobox(timezones(), signal(None))
        .label("Timezone")
        .placeholder("Select a timezone")
        .empty_text("No timezones found.")
}

fn timezones() -> Vec<ListItem<&'static str>> {
    [
        (
            "Americas",
            [
                "(GMT-5) New York",
                "(GMT-8) Los Angeles",
                "(GMT-6) Chicago",
                "(GMT-5) Toronto",
                "(GMT-8) Vancouver",
                "(GMT-3) São Paulo",
            ],
        ),
        (
            "Europe",
            [
                "(GMT+0) London",
                "(GMT+1) Paris",
                "(GMT+1) Berlin",
                "(GMT+1) Rome",
                "(GMT+1) Madrid",
                "(GMT+1) Amsterdam",
            ],
        ),
        (
            "Asia/Pacific",
            [
                "(GMT+9) Tokyo",
                "(GMT+8) Shanghai",
                "(GMT+8) Singapore",
                "(GMT+4) Dubai",
                "(GMT+11) Sydney",
                "(GMT+9) Seoul",
            ],
        ),
    ]
    .into_iter()
    .flat_map(|(region, cities)| cities.map(|city| ListItem::new(city, city).with_group(region)))
    .collect()
}
// end example

// example: separator
fn with_separators() -> impl IntoView {
    combobox(timezones(), signal(None))
        .label("Timezone")
        .placeholder("Select a timezone")
        .empty_text("No timezones found.")
        .separators(true)
}
// end example

// example: large-list
fn large_list() -> impl IntoView {
    let items: Vec<_> = (1..=100)
        .map(|index| ListItem::new(index, format!("Item {index}")))
        .collect();
    combobox(items, signal(None))
        .label("Item")
        .placeholder("Search from 100 items")
        .empty_text("No items found.")
}
// end example

// example: icon-addon
fn icon_addon() -> impl IntoView {
    combobox(timezones(), signal(None))
        .label("Timezone")
        .placeholder("Select a timezone")
        .empty_text("No timezones found.")
        .icon(icon("globe"))
}
// end example

// example: popup
fn in_popup() -> impl IntoView {
    let mut countries = vec![ListItem::new("", "Select country")];
    countries.extend(COUNTRIES.map(|(code, name, _)| ListItem::new(code, name)));
    combobox(countries, signal(Some("")))
        .label("Country")
        .empty_text("No items found.")
        .layout(ComboboxLayout::trigger())
        .style(style().width(256))
}
// end example

// example: form
fn with_form() -> impl IntoView {
    let framework = signal(None);
    let submit = move || {
        let chosen = framework.get().unwrap_or("nothing");
        use_toaster().push(Toast::new(format!(
            "You selected {chosen} as your framework."
        )));
    };
    card(basic::field_group(field(
        "Framework",
        combobox(frameworks(), framework)
            .placeholder("Select a framework")
            .empty_text("No items found."),
    )))
    .footer(button("Submit").on_press(submit))
    .variant(basic::CardSize::Sm)
    .style(style().width(pct(100)).max_width(384))
}
// end example

// example: multiple
fn multiple() -> impl IntoView {
    combobox(frameworks(), signal(vec!["Next.js"]))
        .label("Frameworks")
        .empty_text("No items found.")
        .layout(ComboboxLayout::chips())
        .auto_highlight(true)
        .style(style().width(pct(100)))
}
// end example

// example: multiple-disabled
fn multiple_disabled() -> impl IntoView {
    combobox(frameworks(), signal(vec!["Next.js", "SvelteKit"]))
        .label("Frameworks")
        .empty_text("No items found.")
        .layout(ComboboxLayout::chips())
        .auto_highlight(true)
        .disabled(true)
        .style(style().width(pct(100)))
}
// end example

// example: multiple-invalid
fn multiple_invalid() -> impl IntoView {
    let chosen = |names: &[&'static str]| {
        combobox(frameworks(), signal(names.to_vec()))
            .empty_text("No items found.")
            .layout(ComboboxLayout::chips())
            .auto_highlight(true)
    };
    column((
        chosen(&["Next.js", "SvelteKit"])
            .label("Frameworks")
            .invalid(true),
        field("Frameworks", chosen(&["Next.js", "SvelteKit", "Nuxt.js"]))
            .hint("Please select at least one framework.")
            .error(Some("This field is required.".to_owned())),
    ))
    .style(style().width(pct(100)).gap(16))
}
// end example

// example: no-remove
fn no_remove() -> impl IntoView {
    combobox(frameworks(), signal(vec!["Next.js", "SvelteKit"]))
        .label("Frameworks")
        .empty_text("No items found.")
        .layout(ComboboxLayout::Chips {
            removable: false,
            presentation: SelectPresentation::Popover,
        })
        .auto_highlight(true)
        .style(style().width(pct(100)))
}
// end example

// example: custom-items
fn custom_items() -> impl IntoView {
    let countries: Vec<_> = COUNTRIES
        .iter()
        .map(|&(code, name, continent)| {
            ListItem::new(code, name).with_description(format!("{continent} ({code})"))
        })
        .collect();
    combobox(countries, signal(None))
        .label("Country")
        .placeholder("Search countries...")
        .empty_text("No countries found.")
        .item(|country, _| {
            item_row(move || country.get().label())
                .description(move || country.get().description().unwrap_or_default())
                .variant(basic::ItemSize::Xs)
                .style(style().padding(0))
        })
}
// end example

// example: dialog
fn in_dialog() -> impl IntoView {
    let open = signal(false);
    dialog("Select Framework", open)
        .description("Choose your preferred framework from the list below.")
        .content(|| {
            combobox(frameworks(), signal(None))
                .label("Framework")
                .placeholder("Select a framework")
                .empty_text("No items found.")
        })
        .footer(move || {
            (
                dialog_close("Cancel"),
                button("Confirm").on_press(move || {
                    use_toaster().push(Toast::new("Framework selected."));
                    open.set(false);
                }),
            )
        })
        .attach(button("Open Dialog").variant(ButtonVariant::Outline))
}
// end example

// example: other-inputs
fn other_inputs() -> impl IntoView {
    let libraries = vec![
        ListItem::new("react", "React"),
        ListItem::new("vue", "Vue"),
        ListItem::new("angular", "Angular"),
        ListItem::new("svelte", "Svelte"),
        ListItem::new("solid", "Solid"),
        ListItem::new("preact", "Preact"),
        ListItem::new("next.js", "Next.js"),
    ];
    let wide = || style().width(208);
    (
        combobox(frameworks(), signal(None))
            .label("Framework")
            .placeholder("Select a framework")
            .empty_text("No items found.")
            .style(wide()),
        select(libraries, signal(None))
            .label("Library")
            .placeholder("Select a framework")
            .style(wide()),
        button("Select a framework")
            .variant(ButtonVariant::Outline)
            .end(icon("chevron-down"))
            .style(
                wide()
                    .justify_content(Justify::SpaceBetween)
                    .font_weight(400)
                    .color(kivact::style::color::TEXT_MUTED),
            ),
        text_input(signal(String::new()))
            .label("Framework name")
            .placeholder("Select a framework")
            .style(wide()),
        input_group(text_input(signal(String::new())).placeholder("Select a framework"))
            .label("Framework name")
            .end(icon("chevron-down"))
            .style(wide()),
    )
}
// end example

// example: disabled-items
fn disabled_items() -> impl IntoView {
    let frameworks: Vec<_> = frameworks()
        .into_iter()
        .map(|item| {
            let out = ["Nuxt.js", "Remix"].contains(item.key());
            item.disabled(out)
        })
        .collect();
    combobox(frameworks, signal(None))
        .label("Framework")
        .placeholder("Select a framework")
        .empty_text("No items found.")
}
// end example
