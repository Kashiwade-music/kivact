//! Role: Build a field's label, hint and error and place them around its control.

use crate::field::look::{ControlSide, FieldState, FieldTheme};
use crate::layer::with_recipe_style;
use kivact_core::state::{Value, memo};
use kivact_core::style::{Align, FlexDirection, Justify, Style, style};
use kivact_core::view::Variants;
use kivact_core::view::{
    IntoView, NodeRef, Role, View, column, for_each, node, node_ref, row, show, show_some, text,
};

/// The nodes a field refers to: its root, and the parts its control names.
#[derive(Clone, Copy)]
pub(super) struct Refs {
    pub(super) root: NodeRef,
    pub(super) control: NodeRef,
    pub(super) label: NodeRef,
    pub(super) hint: NodeRef,
    /// The only error message, while there is one.
    pub(super) error: NodeRef,
    /// The list of the messages, while there are several.
    pub(super) error_list: NodeRef,
}

impl Refs {
    pub(super) fn new() -> Self {
        Self {
            root: node_ref(),
            control: node_ref(),
            label: node_ref(),
            hint: node_ref(),
            error: node_ref(),
            error_list: node_ref(),
        }
    }
}

/// The line of a field's label.
pub(super) struct Label {
    pub(super) text: Value<String>,
    pub(super) required: Option<Value<bool>>,
    pub(super) end: Option<View>,
}

/// What every part of one field is drawn with.
pub(super) struct Frame {
    pub(super) refs: Refs,
    pub(super) state: Value<FieldState>,
    pub(super) variants: Variants,
}

/// The parts of a field that are not its control.
pub(super) struct Parts {
    pub(super) frame: Frame,
    pub(super) label: Label,
    pub(super) hint: Option<View>,
    pub(super) errors: Option<Value<Vec<String>>>,
}

/// The direction of a field: a row centers the control on a label alone and
/// starts it at the first line of a described one.
pub(super) fn row_layout(state: FieldState) -> Style {
    if !state.horizontal {
        return style();
    }
    style()
        .flex_direction(FlexDirection::Row)
        .align_items(if state.described {
            Align::Start
        } else {
            Align::Center
        })
}

impl Parts {
    /// Label over control, the hint on the side `hint_above` says.
    pub(super) fn stacked(self, control: View, hint_above: bool) -> Vec<View> {
        let Self {
            frame,
            label,
            hint,
            errors,
        } = self;
        let hint = hint.map(|hint| frame.hint(hint));
        let errors = errors.map(|errors| frame.errors(errors));
        let (above, below) = if hint_above {
            (hint, None)
        } else {
            (None, hint)
        };
        let parts = [
            Some(frame.header(label)),
            above,
            Some(control),
            below,
            errors,
        ];
        parts.into_iter().flatten().collect()
    }

    /// Label, hint and error in a column, with the control before or after it.
    pub(super) fn beside(self, control: View, side: ControlSide) -> Vec<View> {
        let Self {
            frame,
            label,
            hint,
            errors,
        } = self;
        let state = frame.state;
        let texts = column((
            frame.header(label),
            hint.map(|hint| frame.hint(hint)),
            errors.map(|errors| frame.errors(errors)),
        ));
        let content = with_recipe_style(
            texts.style(style().flex_grow(1).min_width(0)),
            |r: &FieldTheme| r.content_recipe(),
            &frame.variants,
            move || state.get(),
        )
        .style(move || {
            // Beside a control the text takes the space the control leaves.
            if state.get().horizontal {
                style().flex_basis(0)
            } else {
                style()
            }
        })
        .into_view();
        match side {
            ControlSide::Start => vec![control, content],
            ControlSide::End => vec![content, control],
        }
    }
}

impl Frame {
    fn header(&self, label: Label) -> View {
        let (refs, state, variants) = (self.refs, self.state, self.variants.clone());
        let words = with_recipe_style(
            text(label.text)
                .role(Role::Text)
                .node_ref(refs.label)
                .on_press(move || refs.control.activate()),
            |r: &FieldTheme| r.label_recipe(),
            &variants,
            move || state.get(),
        );
        let required = label.required;
        let marks = variants.clone();
        let mark = show(
            move || required.is_some_and(|required| required.get()),
            move || {
                with_recipe_style(
                    text("*"),
                    |r: &FieldTheme| r.required_recipe(),
                    &marks,
                    move || state.get(),
                )
            },
        );
        let end = label.end.map(|end| {
            node()
                .style(
                    style()
                        .flex_direction(FlexDirection::Row)
                        .flex_grow(1)
                        .justify_content(Justify::End),
                )
                .child(end)
        });
        with_recipe_style(
            row((words, mark, end)).style(style().align_items(Align::Center)),
            |r: &FieldTheme| r.header_recipe(),
            &variants,
            move || state.get(),
        )
        .into_view()
    }

    fn hint(&self, hint: View) -> View {
        let state = self.state;
        with_recipe_style(
            node().child(hint).node_ref(self.refs.hint),
            |r: &FieldTheme| r.hint_recipe(),
            &self.variants,
            move || state.get(),
        )
        .into_view()
    }

    /// The error message, or a list when there are several.
    fn errors(&self, errors: Value<Vec<String>>) -> View {
        let only = memo(move || {
            errors.with(|errors| match errors.as_slice() {
                [error] => Some(error.clone()),
                _ => None,
            })
        });
        let (state, at) = (self.state, self.refs.error);
        let variants = self.variants.clone();
        let message = show_some(only, move |error| {
            with_recipe_style(
                text(error).role(Role::Alert).node_ref(at),
                |r: &FieldTheme| r.error_recipe(),
                &variants,
                move || state.get(),
            )
        });
        let (at, variants) = (self.refs.error_list, self.variants.clone());
        let list = show(
            move || errors.with(|errors| errors.len() > 1),
            move || error_list(errors, at, state, &variants),
        );
        (message, list).into_view()
    }
}

/// Several messages as a bulleted list. The alert is announced as a whole; the
/// control is described by the box in it, that is by each message.
fn error_list(
    errors: Value<Vec<String>>,
    at: NodeRef,
    state: Value<FieldState>,
    variants: &Variants,
) -> View {
    let items = variants.clone();
    let messages = for_each(errors, String::clone, move |error| {
        // The bullet is drawn like text and says nothing.
        let bullet = text("\u{2022}").role(Role::Generic);
        with_recipe_style(
            row((
                bullet,
                text(error).style(style().flex_basis(0).flex_grow(1).min_width(0)),
            ))
            .style(style().align_items(Align::Start)),
            |r: &FieldTheme| r.error_item_recipe(),
            &items,
            move || state.get(),
        )
    });
    with_recipe_style(
        node()
            .role(Role::Alert)
            .name(move || errors.with(|errors| errors.join(" ")))
            .child(column(messages).node_ref(at)),
        |r: &FieldTheme| r.error_recipe(),
        variants,
        move || state.get(),
    )
    .into_view()
}
