//! Role: The field component that wires a label, hint and error to its control.

use crate::control_scope::{ControlScope, provide_control_scope};
use crate::field::look::{ControlSide, FieldOrientation, FieldState, FieldTheme, FieldVariant};
use crate::field::parts::{Frame, Label, Parts, Refs, row_layout};
use crate::layer::with_base_recipe_style;
use kivact_core::custom::Caller;
use kivact_core::state::{Value, memo};
use kivact_core::view::{Element, IntoView, NodeRef, Role, View, node};
use kivact_macros::component;

/// The width from which a responsive field puts its control beside its label.
const ROW_WIDTH: f64 = 448.0;

/// A field showing `label` with `control` (a text input, a select, a
/// switch, ...). Its root holds the label, the control, the hint and the
/// error message; [`Element`] modifiers apply to it.
///
/// `label` is the visible label, and it is the control's accessible name
/// (`labelled_by`) whatever name the control was built with, so what is
/// seen is what is announced. A check box or a switch in a field does not
/// draw its own label. Pressing the label activates the control as a click
/// would, focusing editable controls and toggling checks. Disabled, hidden or
/// unavailable controls stay inert through the normal activation contract.
///
/// Text: `hint` adds a description (a text, or a view such as a text with a
/// link in it), under the control or, with
/// `hint_above(true)`, over it; `label_end` puts a view (a badge, a link) at
/// the end of the label's line.
///
/// State: `required` marks the label and reports that the control requires a
/// value (validation is owned by the app). `error` shows a message, a
/// `Role::Alert` that describes the control, while the value is `Some`.
/// `errors` shows every message of a list, such as the unmet rules of a
/// password: the same message once, and several as a bulleted list.
/// `.invalid(..)` and `.disabled(..)` on the field reach the control and the
/// label together. The control is invalid when it, the field or the error says so.
///
/// Layout: `orientation` puts the control beside the text instead of below
/// the label, at the side `control_side` names. With
/// `.variant(FieldVariant::Card)` the field is a choice card: pressing
/// anywhere on it activates the control, and `selected` (usually the
/// control's own signal) draws it as chosen.
///
/// ```no_run
/// use kivact::prelude::*;
///
/// fn email() -> impl IntoView {
///     let email = signal(String::new());
///     let error = memo(move || {
///         let email = email.get();
///         (!email.is_empty() && !email.contains('@')).then(|| "Enter an email address".to_owned())
///     });
///     field("Email", text_input(email))
///         .hint("We never share it")
///         .error(error)
/// }
/// ```
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::{ControlSide, FieldOrientation, FieldVariant};
///
/// fn touch_id() -> impl IntoView {
///     let on = signal(false);
///     field("Enable Touch ID", checkbox("Enable Touch ID", on))
///         .hint("Unlock your device with a finger.")
///         .orientation(FieldOrientation::Horizontal)
///         .control_side(ControlSide::Start)
///         .variant(FieldVariant::Card)
///         .selected(on)
/// }
/// ```
#[component]
pub fn field<C: Element + IntoView>(
    label: Value<String>,
    control: C,
    hint: Option<View>,
    #[prop(default = false)] hint_above: bool,
    label_end: Option<View>,
    required: Option<Value<bool>>,
    error: Option<Value<Option<String>>>,
    errors: Option<Value<Vec<String>>>,
    #[prop(default = FieldOrientation::Vertical)] orientation: FieldOrientation,
    #[prop(default = ControlSide::End)] control_side: ControlSide,
    selected: Option<Value<bool>>,
    #[caller] caller: Caller,
) -> impl Element {
    let variants = caller.variants();
    let refs = Refs::new();
    let errors = all_errors(error, errors);
    let (invalid, disabled) = (caller.invalid(), caller.disabled());
    let control = wire(
        control,
        &refs,
        Wiring {
            label,
            required,
            described: hint.is_some(),
            errors,
            invalid,
            disabled,
        },
    );
    let horizontal = in_a_row(orientation, refs.root);
    let has_hint = hint.is_some();
    let focus_visible = refs.control.focus_visible();
    let state = memo(move || FieldState {
        invalid: is(invalid) || has_error(errors),
        disabled: is(disabled),
        horizontal: horizontal.get(),
        described: has_hint || has_error(errors),
        has_error: has_error(errors),
        hint_above,
        selected: is(selected),
        focus_visible: focus_visible.get(),
    });
    let parts = Parts {
        frame: Frame {
            refs,
            state,
            variants: variants.clone(),
        },
        label: Label {
            text: label,
            required,
            end: label_end,
        },
        hint,
        errors,
    };
    let card = variants.get::<FieldVariant>() == Some(FieldVariant::Card);
    let control = if card {
        provide_control_scope(ControlScope::ChoiceCard, move || control)
    } else {
        control.into_view()
    };
    let children = if orientation == FieldOrientation::Vertical {
        parts.stacked(control, hint_above)
    } else {
        parts.beside(control, control_side)
    };
    let root = with_base_recipe_style(
        node().node_ref(refs.root),
        |r: &FieldTheme| r.root_recipe(),
        &variants,
        move || state.get(),
    )
    .base_style(move || row_layout(state.get()))
    .child(children);
    if card {
        // The control takes the keys; the card only forwards the pointer.
        root.role(Role::Generic)
            .on_press(move || refs.control.activate())
    } else {
        root
    }
}

/// What a field tells its control.
struct Wiring {
    label: Value<String>,
    required: Option<Value<bool>>,
    described: bool,
    errors: Option<Value<Vec<String>>>,
    invalid: Option<Value<bool>>,
    disabled: Option<Value<bool>>,
}

/// Name, describe and mark `control` from the field around it.
fn wire<C: Element + IntoView>(control: C, refs: &Refs, wiring: Wiring) -> C {
    let Refs {
        control: target,
        label,
        hint,
        error,
        error_list,
        ..
    } = *refs;
    let mut control = control
        .name(wiring.label)
        .with_node(|node| node.labelled_by(label))
        .node_ref(target);
    if let Some(required) = wiring.required {
        control = control.with_node(|node| node.required(required));
    }
    if wiring.described {
        control = control.with_node(|node| node.described_by(hint));
    }
    let errors = wiring.errors;
    if errors.is_some() {
        control = control.with_node(|node| node.described_by(error).described_by(error_list));
    }
    let own = control.node_mut().authored();
    if errors.is_some() || wiring.invalid.is_some() {
        let own = own.invalid();
        control = control.invalid(move || has_error(errors) || is(wiring.invalid) || is(own));
    }
    if wiring.disabled.is_some() {
        let own = own.disabled();
        control = control.disabled(move || is(wiring.disabled) || is(own));
    }
    control
}

/// Whether the control stands beside the label at the field's width.
fn in_a_row(orientation: FieldOrientation, root: NodeRef) -> Value<bool> {
    match orientation {
        FieldOrientation::Vertical => memo(|| false),
        FieldOrientation::Horizontal => memo(|| true),
        FieldOrientation::Responsive => {
            let rect = root.rect();
            memo(move || rect.get().is_some_and(|rect| rect.width >= ROW_WIDTH))
        }
    }
}

fn is(flag: Option<Value<bool>>) -> bool {
    flag.is_some_and(|flag| flag.get())
}

fn has_error(errors: Option<Value<Vec<String>>>) -> bool {
    errors.is_some_and(|errors| errors.with(|errors| !errors.is_empty()))
}

/// The messages to show, `error` first and each text once; `None` for a field
/// that never has one.
fn all_errors(
    error: Option<Value<Option<String>>>,
    errors: Option<Value<Vec<String>>>,
) -> Option<Value<Vec<String>>> {
    if error.is_none() && errors.is_none() {
        return None;
    }
    Some(memo(move || {
        let error = error.and_then(|error| error.get());
        let errors = errors.map(|errors| errors.get()).unwrap_or_default();
        let mut shown = Vec::new();
        for message in error.into_iter().chain(errors) {
            if !shown.contains(&message) {
                shown.push(message);
            }
        }
        shown
    }))
}
