//! Role: The field recipe state, recipe table and default looks.

use crate::recipe::recipe_table;
use crate::theme::Look;
use kivact_core::style::{FlexDirection, Style, Theme, style};
use kivact_core::view::Variant;
use kivact_macros::Prop;

/// A field: its label, control, hint and error stacked.
pub(crate) fn field(t: &Theme, look: &Look<FieldState>) -> Style {
    let s = style()
        .flex_direction(FlexDirection::Column)
        .gap(t.get(&kivact_core::style::space::XS_VAR));
    if look.variant::<FieldVariant>() != Some(FieldVariant::Card) {
        return s;
    }
    s.padding(t.get(&kivact_core::style::space::MD_VAR))
        .border_radius(t.get(&kivact_core::style::radius::MD_VAR))
        .border(
            1,
            if look.selected {
                kivact_core::style::color::ACCENT
            } else {
                kivact_core::style::color::BORDER
            },
        )
        .hover(style().background(kivact_core::style::color::HOVER))
}

/// The label beside its required mark and trailing content.
pub(crate) fn field_header(t: &Theme, _: &Look<FieldState>) -> Style {
    style().gap(t.get(&kivact_core::style::space::XS_VAR))
}

/// The column of label, hint and error beside the control of a row.
pub(crate) fn field_content(t: &Theme, _: &Look<FieldState>) -> Style {
    style().gap(t.get(&kivact_core::style::space::XS_VAR))
}

/// A field's visible label, in the danger color while the field is invalid.
pub(crate) fn field_label(t: &Theme, state: &Look<FieldState>) -> Style {
    let s = style()
        .font_size(t.get(&kivact_core::style::font::SIZE_SMALL_VAR))
        .font_weight(t.get(&kivact_core::style::font::WEIGHT_STRONG_VAR));
    let s = if state.disabled {
        s.opacity(t.get(&kivact_core::style::control::DISABLED_OPACITY_VAR))
    } else {
        s
    };
    if state.invalid {
        s.color(kivact_core::style::color::DANGER)
    } else {
        s
    }
}

/// The mark of a required field, in the danger color.
pub(crate) fn field_required(t: &Theme, _: &Look<FieldState>) -> Style {
    style()
        .font_size(t.get(&kivact_core::style::font::SIZE_SMALL_VAR))
        .color(kivact_core::style::color::DANGER)
}

/// A field's hint: muted small text.
pub(crate) fn field_hint(t: &Theme, _: &Look<FieldState>) -> Style {
    style()
        .font_size(t.get(&kivact_core::style::font::SIZE_SMALL_VAR))
        .color(kivact_core::style::color::TEXT_MUTED)
}

/// A field's error message: small text in the danger color.
pub(crate) fn field_error(t: &Theme, _: &Look<FieldState>) -> Style {
    style()
        .font_size(t.get(&kivact_core::style::font::SIZE_SMALL_VAR))
        .color(kivact_core::style::color::DANGER)
}

/// One of several messages: its bullet beside its text.
pub(crate) fn field_error_item(t: &Theme, _: &Look<FieldState>) -> Style {
    style().gap(t.get(&kivact_core::style::space::SM_VAR))
}

/// How a [`field`](super::field) places its control against its label.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum FieldOrientation {
    /// The label over the control.
    #[default]
    Vertical,
    /// The label, its hint and its error beside the control.
    Horizontal,
    /// [`Horizontal`](Self::Horizontal) while the field is at least 448 px
    /// wide, the control below its label and hint otherwise.
    Responsive,
}

/// The side of the label a control stands on when both share a row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Prop)]
pub enum ControlSide {
    /// Before the label: a check box or a radio button at the start.
    Start,
    /// After the label, at the end of the row.
    #[default]
    End,
}

/// Standard presentation of a field, given with `.variant(..)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Prop)]
pub enum FieldVariant {
    /// A bordered choice card. Pressing anywhere on it activates the control.
    Card,
}

impl Variant for FieldVariant {}

/// The state of a [`field`](super::field) for the recipes of its parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldState {
    /// Whether the field shows an error message (`Field::error` is `Some` or
    /// `Field::errors` has one) or was marked with `.invalid(..)`.
    pub invalid: bool,
    /// Whether the field was marked with `.disabled(..)`.
    pub disabled: bool,
    /// Whether the control stands beside the label (the orientation in
    /// effect, also for [`FieldOrientation::Responsive`]).
    pub horizontal: bool,
    /// Whether the field has a hint or shows an error, so its text can be
    /// taller than its control.
    pub described: bool,
    /// Whether the field shows an error message under its other texts.
    pub has_error: bool,
    /// Whether the hint stands between the label and the control.
    pub hint_above: bool,
    /// Whether the field's choice is on (`Field::selected`).
    pub selected: bool,
    /// Whether the control has the focus and shows it.
    pub focus_visible: bool,
}

recipe_table! {
    /// The recipes of a [`field`](super::field).
    FieldTheme {
        /// The box of label, control, hint and error.
        root(root_recipe): FieldState = field,
        /// The column of label, hint and error beside a control.
        content(content_recipe): FieldState = field_content,
        /// The row of the label, the required mark and the trailing content.
        header(header_recipe): FieldState = field_header,
        /// The visible label.
        label(label_recipe): FieldState = field_label,
        /// The mark after the label of a required field.
        required(required_recipe): FieldState = field_required,
        /// The hint beside the label or the control.
        hint(hint_recipe): FieldState = field_hint,
        /// The error message under the hint, or the list of several.
        error(error_recipe): FieldState = field_error,
        /// One message of a list, with its bullet.
        error_item(error_item_recipe): FieldState = field_error_item,
    }
}
