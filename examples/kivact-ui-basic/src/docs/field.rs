//! Catalog page of Field: every control under a label, in columns, rows and cards.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::{ControlSide, FieldOrientation, FieldVariant, RadioGroupVariant};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("field", "Field", "Components", include_str!("field.rs"))
        .description("A label, a description and an error wired to a form control.")
        .usage("use kivact::prelude::*;\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "input",
            "Input Fields",
            "Give field a label and a control. hint adds a description, below the control or above it with hint_above. required, disabled and invalid on the field reach its label and its control together.",
            input_fields,
        ))
        .example(Example::new(
            "textarea",
            "Textarea Fields",
            "The control can be any component; a text area takes its height from a style.",
            textarea_fields,
        ))
        .example(Example::new(
            "select",
            "Select Fields",
            "A select in a field is named by the field's label.",
            select_fields,
        ))
        .example(Example::new(
            "checkbox",
            "Checkbox Fields",
            "A check box draws its own label. With a description, put it in a horizontal field at the start; FieldVariant::Card makes the whole field pressable.",
            checkbox_fields,
        ))
        .example(Example::new(
            "radio",
            "Radio Fields",
            "A radio group is one control: its options carry their own descriptions, and field_set gives the group a legend.",
            radio_fields,
        ))
        .example(Example::new(
            "switch",
            "Switch Fields",
            "A horizontal field puts the switch at the end of the row, or at the start with control_side.",
            switch_fields,
        ))
        .example(Example::new(
            "slider",
            "Slider Fields",
            "A hint can follow the value.",
            slider_fields,
        ))
        .example(Example::new(
            "native-select",
            "Native Select Fields",
            "native_select follows the same rules as select.",
            native_select_fields,
        ))
        .example(Example::new(
            "otp",
            "OTP Input Fields",
            "input_otp is one control too: the label names its hidden text field.",
            otp_fields,
        ))
        .example(Example::new(
            "horizontal",
            "Horizontal Fields",
            "FieldOrientation::Horizontal puts the label and the hint beside any control.",
            horizontal_fields,
        ))
}

// example: input
fn input_fields() -> impl IntoView {
    let text_box = |placeholder| text_input(signal(String::new())).placeholder(placeholder);
    basic::field_group((
        field("Basic Input", text_box("Enter text")),
        field("Input with Description", text_box("Enter your username"))
            .hint("Choose a unique username for your account."),
        field("Email Address", text_box("email@example.com"))
            .hint("We'll never share your email with anyone.")
            .hint_above(true),
        field("Required Field", text_box("This field is required"))
            .hint("This field must be filled out.")
            .required(true),
        field("Disabled Input", text_box("Cannot edit").disabled(true))
            .hint("This field is currently disabled."),
        field("Input with Badge", text_box("Enter value"))
            .label_end(kivact::ui::badge("Recommended").variant(basic::BadgeVariant::Secondary)),
        field("Invalid Input", text_box("This field has an error"))
            .hint("This field contains validation errors.")
            .invalid(true),
        field("Disabled Field", text_box("Cannot edit"))
            .hint("This field is currently disabled.")
            .disabled(true),
    ))
}
// end example

// example: textarea
fn textarea_fields() -> impl IntoView {
    let area = |placeholder| text_area(signal(String::new())).placeholder(placeholder);
    basic::field_group((
        field("Basic Textarea", area("Enter your message")),
        field(
            "Comments",
            area("Share your thoughts...").style(style().min_height(100)),
        )
        .hint("Maximum 500 characters allowed."),
        field("Bio", area("I am a...").style(style().min_height(120)))
            .hint("Tell us about yourself in a few sentences.")
            .hint_above(true),
        field("Message", area("Enter your message"))
            .hint("Enter your message so it is long enough to test the layout."),
        field("Invalid Textarea", area("This field has an error"))
            .hint("This field contains validation errors.")
            .invalid(true),
        field("Disabled Field", area("Cannot edit"))
            .hint("This field is currently disabled.")
            .disabled(true),
    ))
}
// end example

// example: select
fn select_fields() -> impl IntoView {
    let options = || {
        vec![
            ListItem::new("option1", "Option 1"),
            ListItem::new("option2", "Option 2"),
            ListItem::new("option3", "Option 3"),
        ]
    };
    let countries = vec![
        ListItem::new("us", "United States"),
        ListItem::new("uk", "United Kingdom"),
        ListItem::new("ca", "Canada"),
    ];
    let timezones = vec![
        ListItem::new("utc", "UTC"),
        ListItem::new("est", "Eastern Time"),
        ListItem::new("pst", "Pacific Time"),
    ];
    basic::field_group((
        field(
            "Basic Select",
            select(options(), signal(None)).placeholder("Choose an option"),
        ),
        field(
            "Country",
            select(countries, signal(None)).placeholder("Select your country"),
        )
        .hint("Select the country where you currently reside."),
        field(
            "Timezone",
            select(timezones, signal(None)).placeholder("Select timezone"),
        )
        .hint("Choose your local timezone for accurate scheduling.")
        .hint_above(true),
        field(
            "Invalid Select",
            select(options(), signal(None)).placeholder("This field has an error"),
        )
        .hint("This field contains validation errors.")
        .invalid(true),
        field(
            "Disabled Field",
            select(options(), signal(None)).placeholder("Cannot select"),
        )
        .hint("This field is currently disabled.")
        .disabled(true),
    ))
}
// end example

// example: checkbox
fn checkbox_fields() -> impl IntoView {
    let touch_id = signal(false);
    basic::field_group((
        checkbox("I agree to the terms and conditions", signal(true)),
        field(
            "Accept terms and conditions",
            checkbox("Accept terms and conditions", signal(false)),
        )
        .orientation(FieldOrientation::Horizontal),
        field(
            "Subscribe to newsletter",
            checkbox("Subscribe to newsletter", signal(false)),
        )
        .hint("Receive weekly updates about new features and promotions.")
        .orientation(FieldOrientation::Horizontal)
        .control_side(ControlSide::Start),
        field("Enable Touch ID", checkbox("Enable Touch ID", touch_id))
            .hint("Enable Touch ID to quickly unlock your device.")
            .orientation(FieldOrientation::Horizontal)
            .control_side(ControlSide::Start)
            .variant(FieldVariant::Card)
            .selected(touch_id),
        basic::field_set(basic::choice_group((
            checkbox("Dark mode", signal(false)),
            checkbox("Compact view", signal(false)),
            checkbox("Enable notifications", signal(false)),
        )))
        .legend("Preferences")
        .variant(basic::FieldLegendVariant::Label)
        .description("Select all that apply to customize your experience."),
        checkbox("Invalid checkbox", signal(false)).invalid(true),
        checkbox("Disabled checkbox", signal(false)).disabled(true),
    ))
}
// end example

// example: radio
fn radio_fields() -> impl IntoView {
    let plans = vec![
        ListItem::new("free", "Free Plan"),
        ListItem::new("pro", "Pro Plan"),
        ListItem::new("enterprise", "Enterprise"),
    ];
    let levels = vec![
        ListItem::new("high", "High"),
        ListItem::new("medium", "Medium"),
        ListItem::new("low", "Low"),
    ];
    let touch_id = || {
        vec![
            ListItem::new("touch", "Enable Touch ID")
                .with_description("Enable Touch ID to quickly unlock your device."),
        ]
    };
    let two = |label: &str| {
        vec![
            ListItem::new(1, format!("{label} Option 1")),
            ListItem::new(2, format!("{label} Option 2")),
        ]
    };
    let set = |legend: &'static str, group| {
        basic::field_set(basic::choice_group(group))
            .legend(legend)
            .variant(basic::FieldLegendVariant::Label)
    };
    basic::field_group((
        set(
            "Subscription Plan",
            radio_group("Subscription Plan", plans, signal(Some("free"))).into_view(),
        ),
        set(
            "Battery Level",
            radio_group("Battery Level", levels, signal(None)).into_view(),
        )
        .description("Choose your preferred battery level."),
        radio_group("Unlock", touch_id(), signal(None)),
        radio_group("Unlock", touch_id(), signal(None)).variant(RadioGroupVariant::Card),
        set(
            "Invalid Radio Group",
            radio_group("Invalid Radio Group", two("Invalid"), signal(None))
                .invalid(true)
                .into_view(),
        ),
        set(
            "Disabled Radio Group",
            radio_group("Disabled Radio Group", two("Disabled"), signal(None))
                .disabled(true)
                .into_view(),
        ),
    ))
}
// end example

// example: switch
fn switch_fields() -> impl IntoView {
    let setting = |label: &'static str, on: bool| {
        field(label, switch(label, signal(on))).orientation(FieldOrientation::Horizontal)
    };
    basic::field_group((
        setting("Airplane Mode", false).hint("Turn on airplane mode to disable all connections."),
        setting("Dark Mode", false),
        setting("Marketing Emails", false)
            .hint("Receive emails about new products, features, and more.")
            .control_side(ControlSide::Start),
        field(
            "Privacy Settings",
            column((
                switch("Make profile visible to others", signal(true)),
                switch("Show email on profile", signal(false)),
            ))
            .style(style().gap(8)),
        )
        .hint("Manage your privacy preferences.")
        .hint_above(true),
        setting("Invalid Switch", false)
            .hint("This switch has validation errors.")
            .invalid(true),
        setting("Disabled Switch", false)
            .hint("This switch is currently disabled.")
            .disabled(true),
    ))
}
// end example

// example: slider
fn slider_fields() -> impl IntoView {
    let brightness = signal(75.0);
    let (cold, hot) = (signal(0.3), signal(0.7));
    let (cheap, dear) = (signal(25.0), signal(75.0));
    let (red, green, blue) = (signal(10.0), signal(20.0), signal(70.0));
    basic::field_group((
        field("Volume", slider(signal(50.0))),
        field("Screen Brightness", slider(brightness).step(5.0))
            .hint(move || format!("Current brightness: {}%", brightness.get())),
        field(
            "Video Quality",
            slider(signal(720.0)).range(360.0..=1080.0).step(360.0),
        )
        .hint("Higher quality uses more bandwidth.")
        .hint_above(true),
        field(
            "Temperature Range",
            slider([cold, hot]).range(0.0..=1.0).step(0.1),
        )
        .hint(move || format!("Range: {:.1} - {:.1}", cold.get(), hot.get())),
        field("Price Range", slider([cheap, dear]).step(5.0))
            .hint(move || format!("${} - ${}", cheap.get(), dear.get())),
        field("Color Balance", slider([red, green, blue]).step(10.0)).hint(move || {
            format!(
                "Red: {}%, Green: {}%, Blue: {}%",
                red.get(),
                green.get(),
                blue.get()
            )
        }),
        field("Invalid Slider", slider(signal(30.0)))
            .hint("This slider has validation errors.")
            .invalid(true),
        field("Disabled Slider", slider(signal(50.0)))
            .hint("This slider is currently disabled.")
            .disabled(true),
    ))
}
// end example

// example: native-select
fn native_select_fields() -> impl IntoView {
    let options = || {
        vec![
            ListItem::new("option1", "Option 1"),
            ListItem::new("option2", "Option 2"),
            ListItem::new("option3", "Option 3"),
        ]
    };
    let countries = || {
        vec![
            ListItem::new("us", "United States"),
            ListItem::new("uk", "United Kingdom"),
            ListItem::new("ca", "Canada"),
        ]
    };
    let timezones = vec![
        ListItem::new("utc", "UTC"),
        ListItem::new("est", "Eastern Time"),
        ListItem::new("pst", "Pacific Time"),
    ];
    basic::field_group((
        field(
            "Basic Native Select",
            basic::native_select(options(), signal(None)).placeholder("Choose an option"),
        ),
        field(
            "Country",
            basic::native_select(countries(), signal(None)).placeholder("Select your country"),
        )
        .hint("Select the country where you currently reside."),
        field(
            "Timezone",
            basic::native_select(timezones, signal(None)).placeholder("Select timezone"),
        )
        .hint("Choose your local timezone for accurate scheduling.")
        .hint_above(true),
        field(
            "Grouped Options",
            basic::native_select(countries(), signal(None)).placeholder("Select a region"),
        )
        .hint("Native select with grouped options using optgroup."),
        field(
            "Invalid Native Select",
            basic::native_select(options(), signal(None)).placeholder("This field has an error"),
        )
        .hint("This field contains validation errors.")
        .invalid(true),
        field(
            "Disabled Field",
            basic::native_select(options(), signal(None)).placeholder("Cannot select"),
        )
        .hint("This field is currently disabled.")
        .disabled(true),
    ))
}
// end example

// example: otp
fn otp_fields() -> impl IntoView {
    let code = |length| basic::input_otp(signal(String::new()), length);
    basic::field_group((
        field("Verification Code", code(6)),
        field("Enter OTP", code(6)).hint("Enter the 6-digit code sent to your email."),
        field("Two-Factor Authentication", code(6).groups([3, 3]))
            .hint("Enter the code from your authenticator app."),
        field("PIN Code", code(4)).hint("Enter your 4-digit PIN (numbers only)."),
        field("Invalid OTP", code(6))
            .hint("This OTP field contains validation errors.")
            .invalid(true),
        field("Disabled OTP", code(6))
            .hint("This OTP field is currently disabled.")
            .disabled(true),
    ))
}
// end example

// example: horizontal
fn horizontal_fields() -> impl IntoView {
    let fruits = vec![
        ListItem::new("apple", "Apple"),
        ListItem::new("banana", "Banana"),
        ListItem::new("orange", "Orange"),
    ];
    let countries = vec![
        ListItem::new("us", "United States"),
        ListItem::new("uk", "United Kingdom"),
        ListItem::new("ca", "Canada"),
    ];
    basic::field_group((
        field(
            "Username",
            text_input(signal(String::new())).placeholder("johndoe"),
        )
        .hint("Enter your preferred username.")
        .orientation(FieldOrientation::Horizontal),
        field(
            "Bio",
            text_area(signal(String::new())).placeholder("Tell us about yourself..."),
        )
        .hint("Write a short description about yourself.")
        .orientation(FieldOrientation::Horizontal),
        field(
            "Email Notifications",
            switch("Email Notifications", signal(false)),
        )
        .hint("Receive email updates about your account.")
        .orientation(FieldOrientation::Horizontal),
        field(
            "Favorite Fruit",
            select(fruits, signal(None)).placeholder("Select a fruit"),
        )
        .hint("Choose your favorite fruit.")
        .orientation(FieldOrientation::Horizontal),
        field(
            "Country",
            basic::native_select(countries, signal(None)).placeholder("Select a country"),
        )
        .hint("Select your country.")
        .orientation(FieldOrientation::Horizontal),
        field("Volume", slider(signal(50.0)))
            .hint("Adjust the volume level.")
            .orientation(FieldOrientation::Horizontal),
    ))
}
// end example
