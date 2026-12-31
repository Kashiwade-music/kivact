//! Role: The number input component, its draft text and its rendering.

use crate::button_group::look::ButtonGroupMemberKind;
use crate::number_input::look::{NumberInputState, NumberInputTheme};

use crate::button_group::joined;
use crate::control_scope::{ControlScope, provide_control_scope};
use crate::control_semantics::ControlSemantics;
use crate::control_size::{ControlSize, default_control_size};
use crate::layer::{with_base_recipe_style, with_recipe_style};
use crate::text_input::text_input;
use crate::{ButtonVariant, button};
use kivact_core::custom::Caller;
use kivact_core::i18n::{FractionDigits, Grouping, Locale, NumberStyle, message, use_locale};
use kivact_core::state::{Callback, Signal, Value, binding};
use kivact_core::style::{Track, auto, style};
use kivact_core::view::EditPhase;
use kivact_core::view::{Element, grid, icon, node_ref};
use kivact_interaction::{DraftCommit, DraftOptions, ScalarRange, use_draft, use_scalar};
use kivact_macros::component;

/// A number field that edits `value` within `range`. Name it with `label`
/// (the editor's accessible name), or with [`field`](crate::field). In an
/// [`input_group`](crate::input_group) it takes the group's label without one.
///
/// The text shown is the value; each text that parses to a number is written
/// at once, clamped to the range and rounded to its step. The text the user
/// typed stays while the field has the focus, and the field shows the written
/// value when it loses the focus. Arrow Up and Arrow Down
/// change the value by one step, Page Up and Page Down by ten, and Home and End
/// go to the bounds ([`use_scalar`]'s keys of a spin button). The buttons,
/// named by the messages `stepper.decrease` ("Decrease") and
/// `stepper.increase` ("Increase"), change it by one step: the range's step,
/// or 1 when it has none.
///
/// The editor precedes the step buttons in focus/semantic order, so activating
/// a surrounding field label focuses the value without stepping it. Structural
/// grid placement keeps the visible order decrease, editor, increase. Step buttons
/// keep focus on the editor and do not add tab stops. Invalid typed text is
/// exposed as invalid until it is corrected or the field loses focus.
///
/// Setters: `label` names the editor, `size` is the size of the box (by default
/// that of the group around it), and `on_edit` reports each key press,
/// button press or written text as one edit (`Begin`, the write, `Commit`),
/// as every standard component that writes a value does.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::interaction::ScalarRange;
/// use kivact::ui::number_input;
///
/// fn quantity() -> impl IntoView {
///     let value = signal(2.0);
///     let range = ScalarRange::new(0.0, 10.0).unwrap().with_step(1.0).unwrap();
///     number_input(value, range).label("Quantity")
/// }
/// ```
///
/// Keep the precision of the step and the bounds (the step grid starts at the
/// minimum and the maximum clamps), or the full value without a step.
#[component]
pub fn number_input(
    value: Signal<f64>,
    range: Value<ScalarRange>,
    label: Option<Value<String>>,
    size: Option<Value<ControlSize>>,
    on_edit: Option<Callback<EditPhase>>,
    #[caller] caller: Caller,
) -> impl Element {
    let semantics = ControlSemantics::of(&caller, label).with_groups("number_input", &caller);
    let variants = caller.variants();
    let size = size.unwrap_or_else(default_control_size);
    let (disabled, invalid) = (semantics.is_disabled(), semantics.is_invalid());
    let root = grid(())
        .base_style(style().grid_template_columns((auto(), Track::fr(1), auto())))
        .disabled(disabled);
    let root = match semantics.name {
        Some(name) => root.name(name),
        None => root,
    };
    let mut number = use_scalar(value, range);
    if let Some(on_edit) = on_edit {
        number = number.on_edit(move |phase| on_edit.call(phase));
    }
    let shown = number.value();
    let locale = use_locale();
    // Scalar owns the numeric write; the draft writes its accepted value through it.
    let writer = binding(shown, move |next: f64| {
        number.once(|| number.set(next));
    });
    let draft = use_draft(
        writer,
        DraftOptions::new(
            move |value: &f64| format_value(*value, range.get(), &locale.get()),
            move |text: &String| locale.get().parse_number(text),
        )
        .commit(DraftCommit::Live),
    );
    let input_ref = node_ref();
    // Leaving the field shows the written value again.
    draft.settle_on_blur(input_ref.focused());
    let field = semantics
        .give_to(text_input(draft.editor()))
        .size(size)
        .invalid(move || {
            invalid.get()
                || (draft.is_editing().get()
                    && text_invalid(&draft.draft().get(), range.get(), &locale.get()))
        })
        .with_node(|node| node.base_style(style().grid_row(1).grid_column(2)))
        .node_ref(input_ref)
        .with_node(|node| node.part(number.input()));
    let part = kivact_core::custom::part(|input| input);
    let input = part.state();
    let state = move || NumberInputState {
        input: input.get(),
        size: size.get(),
    };
    let field = with_recipe_style(
        field,
        |r: &NumberInputTheme| r.input_recipe(),
        &variants,
        state,
    );
    let root = with_base_recipe_style(
        root.part(part),
        |r: &NumberInputTheme| r.root_recipe(),
        &variants,
        state,
    );
    // The number input is one control of a group around it; its parts are not.
    let parts = provide_control_scope(ControlScope::Free, move || {
        let decrease = step_button(number, input_ref, disabled, false).size(size);
        let increase = step_button(number, input_ref, disabled, true).size(size);
        (field, decrease, increase)
    });
    joined(root, &variants, ButtonGroupMemberKind::Field).child(parts)
}

/// Render a spinbutton step action while keeping focus in its editor.
fn step_button(
    number: kivact_interaction::ScalarApi,
    input_ref: kivact_core::view::NodeRef,
    disabled: Value<bool>,
    increase: bool,
) -> crate::Button {
    let (label, glyph, column, steps) = if increase {
        (message("stepper.increase", "Increase"), "plus", 3, 1.0)
    } else {
        (message("stepper.decrease", "Decrease"), "minus", 1, -1.0)
    };
    button(label)
        .with_node(|node| {
            node.base_style(style().grid_row(1).grid_column(column))
                .focusable(false)
                .focus_on_press(input_ref)
        })
        .disabled(disabled)
        .variant(ButtonVariant::Ghost)
        .hide_label(true)
        .icon(icon(glyph))
        .on_press(move || {
            number.once(|| number.step_by(steps));
        })
}

/// Validate a pending textual edit against the caller's current numeric bounds.
fn text_invalid(text: &str, range: ScalarRange, locale: &Locale) -> bool {
    locale
        .parse_number(text)
        .is_none_or(|value| !value.is_finite() || value < range.min() || value > range.max())
}

fn format_value(value: f64, range: ScalarRange, locale: &Locale) -> String {
    let places = range.step().map_or_else(
        || places(value),
        |step| {
            places(step)
                .max(places(range.min()))
                .max(places(range.max()))
        },
    );
    locale.format_number(
        value,
        NumberStyle {
            fraction_digits: FractionDigits::Range {
                min: 0,
                max: places.min(255) as u8,
            },
            grouping: Grouping::None,
        },
    )
}

/// Decimal places required by the step, including a decimal exponent.
fn places(step: f64) -> usize {
    let text = step.to_string();
    let (mantissa, exponent) =
        text.split_once('e')
            .map_or((text.as_str(), 0), |(mantissa, exponent)| {
                (
                    mantissa,
                    exponent
                        .parse::<i32>()
                        .expect("invariant: f64 exponent is an integer"),
                )
            });
    let decimals = mantissa
        .split_once('.')
        .map_or(0, |(_, decimals)| decimals.len());
    (decimals as i32 - exponent).max(0) as usize
}
