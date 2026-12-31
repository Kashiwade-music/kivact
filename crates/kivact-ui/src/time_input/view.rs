//! Role: Time field and its wheel dialog.
use crate::button_group::{fills_group, joined_row};
use crate::control_semantics::ControlSemantics;
use crate::control_size::{ControlSize, default_control_size};
use crate::helpers::open_while_enabled;
use crate::layer::with_recipe_style;
use crate::time_input::look::TimeInputTheme;
use crate::{ButtonVariant, DatePresentation, button, dialog, text_input};
use kivact_core::custom::{Caller, PartState};
use kivact_core::i18n::{TimeOfDay, TimeStyle, message, use_locale};
use kivact_core::state::{IntoValue, Signal, Value};
use kivact_core::style::style;
use kivact_core::view::{
    Element, Handled, IntoView, Key, KeyEvent, Node, Variants, column, icon, node, node_ref,
};
use kivact_interaction::{DateFieldApi, DateFieldOptions, DatePanel, TypedCheck, use_date_field};
use kivact_macros::component;

/// A wall-clock time field with hours and minutes, optionally seconds.
///
/// Edit optional wall-clock time, independently of date and time zone.
/// Name it with `label`. The field's accessible name is `label`, and the
/// title of the wheel dialog. Inside a [`field`](crate::field) the field's
/// label names it.
///
/// Setters: `label`, `picker_label` (the separate picker button's name),
/// `placeholder` (default "HH:MM"), `size` (by default that of the group around it),
/// `format` (its seconds), `min` and `max` (the accepted wall-clock times),
/// `presentation` (popup or touch sheet), and `picker` (true), which adds the
/// button that opens the wheels.
#[component]
pub fn time_input(
    value: Signal<Option<TimeOfDay>>,
    label: Option<Value<String>>,
    picker_label: Option<Value<String>>,
    placeholder: Option<Value<String>>,
    size: Option<Value<ControlSize>>,
    format: Option<Value<TimeStyle>>,
    #[prop(default = None::<TimeOfDay>)] min: Value<Option<TimeOfDay>>,
    #[prop(default = None::<TimeOfDay>)] max: Value<Option<TimeOfDay>>,
    #[prop(default = DatePresentation::Adaptive)] presentation: DatePresentation,
    #[prop(default = true)] picker: bool,
    #[caller] caller: Caller,
) -> impl Element {
    let seconds: Value<bool> = match format {
        Some(format) => (move || format.get().seconds).into_value(),
        None => false.into_value(),
    };
    let options = TimeField {
        value,
        semantics: ControlSemantics::of(&caller, label).for_inner_control("time_input", &caller),
        picker_label,
        placeholder,
        size: size.unwrap_or_else(default_control_size),
        seconds,
        min,
        max,
        presentation,
        has_picker: picker,
    };
    time_field(options, &caller.variants())
}

/// What a time field is built from.
pub(crate) struct TimeField {
    pub(crate) value: Signal<Option<TimeOfDay>>,
    /// The name and the marks of the editor.
    pub(crate) semantics: ControlSemantics,
    pub(crate) picker_label: Option<Value<String>>,
    pub(crate) placeholder: Option<Value<String>>,
    pub(crate) size: Value<ControlSize>,
    pub(crate) seconds: Value<bool>,
    pub(crate) min: Value<Option<TimeOfDay>>,
    pub(crate) max: Value<Option<TimeOfDay>>,
    pub(crate) presentation: DatePresentation,
    pub(crate) has_picker: bool,
}

/// The time field and, if it has one, its wheel dialog. `variants` are the look
/// the field takes: its own and those of the component it is built in (a
/// date-time field passes its own).
pub(crate) fn time_field(options: TimeField, variants: &Variants) -> Node {
    let TimeField {
        value,
        semantics,
        picker_label,
        placeholder,
        size,
        seconds,
        min,
        max,
        presentation,
        has_picker,
    } = options;
    let locale = use_locale();
    let state = time_controller(value, seconds, min, max);
    let draft = state.editor(move |time| {
        locale.get().format_time(
            time,
            TimeStyle {
                seconds: seconds.get(),
            },
        )
    });
    let marked = semantics.is_invalid();
    let field = semantics
        .give_to(text_input(draft))
        .size(size)
        .placeholder(placeholder.unwrap_or_else(|| message("time.placeholder", "HH:MM")))
        .invalid(move || marked.get() || state.is_invalid().get())
        .on_commit(move |text| state.commit(text));
    if !has_picker {
        return node()
            .base_style(style().flex_grow(1).min_width(0))
            .child(field);
    }
    let input_ref = node_ref();
    let button_ref = node_ref();
    let return_focus = state.picker().return_focus(button_ref);
    let open = open_while_enabled(
        state.picker().open(DatePanel::Time, button_ref),
        semantics.disabled,
    );
    let field = field
        .node_ref(input_ref)
        .with_node(|n| n.expanded(open))
        .forward_keys(vec![Key::ArrowDown])
        .on_key(move |event: KeyEvent| {
            if event.key() == Key::ArrowDown {
                state.picker().show(DatePanel::Time, input_ref);
                Handled::Yes
            } else {
                Handled::No
            }
        });
    let toggle = button(picker_label.unwrap_or_else(|| message("time.open", "Choose time")))
        .variant(ButtonVariant::Ghost)
        .size(size)
        .disabled(semantics.is_disabled())
        .hide_label(true)
        .icon(icon("clock"))
        .node_ref(button_ref);
    let wheels = presentation
        .surface(dialog(semantics.text(), open))
        .with_variants(variants)
        .return_focus(return_focus)
        .hide_title(true)
        .content(move || {
            column((
                crate::date_parts::wheel::time_panel(value, seconds),
                button(message("time.save", "Save")).on_press(move || state.picker().hide()),
            ))
        })
        .attach(toggle);
    fills_group(node()).child(with_recipe_style(
        joined_row(vec![field.into_view(), wheels]),
        |r: &TimeInputTheme| r.root_recipe(),
        variants,
        PartState::default,
    ))
}

fn time_controller(
    value: Signal<Option<TimeOfDay>>,
    seconds: Value<bool>,
    min: Value<Option<TimeOfDay>>,
    max: Value<Option<TimeOfDay>>,
) -> DateFieldApi<TimeOfDay> {
    let key = |time: TimeOfDay| (time.hour, time.minute, time.second);
    use_date_field(
        value,
        DateFieldOptions::new(
            move |text: &str| super::parse::parse_time(text, seconds.get()),
            move |time| {
                min.get().is_none_or(|min| key(time) >= key(min))
                    && max.get().is_none_or(|max| key(time) <= key(max))
            },
        )
        .check(TypedCheck::WhileTyping),
    )
}
