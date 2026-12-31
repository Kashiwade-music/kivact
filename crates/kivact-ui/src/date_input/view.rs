//! Role: Build an editable date and its keyboard-accessible picker.
use crate::button_group::{fills_group, joined_row};
use crate::control_semantics::ControlSemantics;
use crate::control_size::{ControlSize, default_control_size};
use crate::date_input::look::DateInputTheme;
use crate::date_parts::trigger::FieldPresentation;
use crate::dialog::DialogKind;
use crate::helpers::open_while_enabled;
use crate::layer::{over_inherited, with_recipe_style};
use crate::{ButtonVariant, Calendar, Dialog, button, calendar, dialog, text_input};
use kivact_core::custom::PartState;
use kivact_core::geometry::Edge;
use kivact_core::i18n::{CalendarDate, DateStyle, Weekday, message, use_locale};
use kivact_core::state::{IntoText, IntoValue, Signal, Value, binding};
use kivact_core::view::{
    Element, Handled, IntoView, Key, KeyEvent, Node, NodeRef, OverlayAlign, Placement, View, icon,
    node, node_ref,
};
use kivact_interaction::{
    DateFieldApi, DateFieldOptions, DatePanel, TextCheck, TypedText, use_date_field,
};
use std::rc::Rc;
/// The surface used for date and time picking.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DatePresentation {
    #[default]
    Adaptive,
    Desktop,
    BottomSheet,
}
impl DatePresentation {
    pub(crate) fn sheet(self) -> bool {
        match self {
            Self::Adaptive => kivact_core::platform::capabilities().get().touch,
            Self::Desktop => false,
            Self::BottomSheet => true,
        }
    }
    /// `dialog` as the surface this presentation opens a picker in.
    pub(crate) fn surface(self, dialog: Dialog) -> Dialog {
        if self.sheet() {
            dialog
                .kind(DialogKind::Drawer(Edge::Bottom))
                .drag_handle(true)
        } else {
            dialog
                .kind(DialogKind::Popover)
                .placement(Placement::Below.align(OverlayAlign::Start))
        }
    }
}
// xtask-allow(state): independent: label names the field and is present only when the caller set it (the Option records only that), picker_label names the picker button, valid is an optional caller output binding for draft validity and week_start an optional calendar override, size an optional size of its own; each is set only by its by-value setter
/// An editable locale-sensitive date, created by [`date_input`].
pub struct DateInput {
    root: Node,
    inherited: kivact_core::view::Variants,
    label: Option<Value<String>>,
    picker_label: Option<Value<String>>,
    value: Signal<Option<CalendarDate>>,
    format: Value<DateStyle>,
    custom_format: Option<Rc<dyn Fn(CalendarDate) -> String>>,
    placeholder: Value<String>,
    size: Option<Value<ControlSize>>,
    valid: Option<Signal<bool>>,
    min: Value<Option<CalendarDate>>,
    max: Value<Option<CalendarDate>>,
    week_start: Option<Value<Weekday>>,
    presentation: DatePresentation,
    configure: Option<Rc<dyn Fn(Calendar) -> Calendar>>,
}
/// Edit an optional date. Enter commits valid text; Arrow Down opens the picker.
/// Name it with [`label`](DateInput::label).
#[track_caller]
pub fn date_input(value: Signal<Option<CalendarDate>>) -> DateInput {
    DateInput {
        inherited: kivact_core::view::Variants::default(),
        root: node(),
        label: None,
        picker_label: None,
        value,
        format: DateStyle::Iso.into_value(),
        custom_format: None,
        placeholder: message("date.placeholder", "YYYY-MM-DD"),
        size: None,
        valid: None,
        min: None.into_value(),
        max: None.into_value(),
        week_start: None,
        presentation: DatePresentation::Adaptive,
        configure: None,
    }
}
impl DateInput {
    /// The editor's accessible name (and the title of the picker when it is
    /// attached as a trigger). Inside a [`field`](crate::field) the field's
    /// label names it.
    #[track_caller]
    pub fn label(mut self, label: impl IntoText) -> Self {
        self.label = Some(label.into_text_value());
        self
    }

    /// Name the separate picker button independently of the text editor.
    #[track_caller]
    pub fn picker_label(mut self, label: impl IntoText) -> Self {
        self.picker_label = Some(label.into_text_value());
        self
    }

    pub(crate) fn with_variants(mut self, variants: &kivact_core::view::Variants) -> Self {
        self.inherited = variants.clone();
        self
    }
    /// Date text format, read reactively.
    #[track_caller]
    pub fn format(mut self, format: impl IntoValue<DateStyle>) -> Self {
        self.format = format.into_value();
        self.custom_format = None;
        self
    }
    /// Custom application presentation for an existing date.
    pub fn format_with(mut self, format: impl Fn(CalendarDate) -> String + 'static) -> Self {
        self.custom_format = Some(Rc::new(format));
        self
    }
    /// Text displayed while the optional value is empty.
    #[track_caller]
    pub fn placeholder(mut self, text: impl IntoText) -> Self {
        self.placeholder = text.into_text_value();
        self
    }
    /// The size of the field; by default that of the group around it.
    #[track_caller]
    pub fn size(mut self, size: impl IntoValue<ControlSize>) -> Self {
        self.size = Some(size.into_value());
        self
    }
    /// Publish whether the current typed draft is a valid optional date.
    pub fn valid(mut self, valid: Signal<bool>) -> Self {
        self.valid = Some(valid);
        self
    }
    /// Earliest accepted date.
    #[track_caller]
    pub fn min(mut self, min: impl IntoValue<Option<CalendarDate>>) -> Self {
        self.min = min.into_value();
        self
    }
    /// Latest accepted date.
    #[track_caller]
    pub fn max(mut self, max: impl IntoValue<Option<CalendarDate>>) -> Self {
        self.max = max.into_value();
        self
    }
    /// First column of the calendar.
    #[track_caller]
    pub fn week_start(mut self, day: impl IntoValue<Weekday>) -> Self {
        self.week_start = Some(day.into_value());
        self
    }
    /// Choose the popup surface.
    pub fn presentation(mut self, presentation: DatePresentation) -> Self {
        self.presentation = presentation;
        self
    }
    /// Configure every calendar option, including range-independent constraints and marks.
    pub fn calendar(mut self, configure: impl Fn(Calendar) -> Calendar + 'static) -> Self {
        self.configure = Some(Rc::new(configure));
        self
    }
}
impl Element for DateInput {
    fn node_mut(&mut self) -> &mut Node {
        &mut self.root
    }
}
impl IntoView for DateInput {
    fn into_view(self) -> View {
        self.render(FieldPresentation::Text).into_view()
    }
}
impl DateInput {
    /// Open the configured picker from a caller-owned button, without a text editor.
    /// The trigger keeps its handlers, focus identity and accessible name.
    pub fn attach<T: Element + IntoView + 'static>(self, trigger: T) -> Node {
        self.render(FieldPresentation::trigger(trigger))
    }
    fn render(self, field: FieldPresentation) -> Node {
        let caller = self.root.authored();
        let variants = over_inherited(&caller.variants(), &self.inherited);
        let locale = use_locale();
        let (state, announcement) =
            date_controller(self.value, self.valid, self.min, self.max, locale);
        let size = self.size.unwrap_or_else(default_control_size);
        let attach = match field {
            FieldPresentation::Trigger(attach) => attach,
            FieldPresentation::Text => {
                let semantics = ControlSemantics::of(&caller, self.label)
                    .for_inner_control("date_input", &caller);
                let toggle = Toggle {
                    label: self
                        .picker_label
                        .unwrap_or_else(|| message("date.open", "Choose date")),
                    button: node_ref(),
                    disabled: semantics.disabled,
                };
                let title = message("date.open", "Choose date");
                let (open, picker) =
                    self.picker(state, title, toggle.button, toggle.disabled, &variants);
                let picker = picker.attach(toggle.view(size));
                let error_ref = node_ref();
                let error = date_diagnostic(state, locale, error_ref);
                let field = self
                    .editor(semantics, state, error_ref)
                    .size(size)
                    .with_node(|node| node.expanded(open));
                return date_layout(self.root, field, picker, error, announcement, &variants);
            }
        };
        let semantics = ControlSemantics::of(&caller, self.label);
        let (_, picker) = self.picker(
            state,
            semantics.text(),
            attach.focus,
            semantics.disabled,
            &variants,
        );
        self.root.child(attach.view(picker, semantics.disabled))
    }

    /// The picker, titled `title`, and its open state. The focus returns to
    /// `invoker`, or to the node that opened it.
    fn picker(
        &self,
        state: DateFieldApi<CalendarDate>,
        title: Value<String>,
        invoker: NodeRef,
        disabled: Option<Value<bool>>,
        variants: &kivact_core::view::Variants,
    ) -> (Signal<bool>, Dialog) {
        let open = open_while_enabled(state.picker().open(DatePanel::Date, invoker), disabled);
        let content = picker_content(
            self.value,
            state,
            self.min,
            self.max,
            self.week_start,
            self.presentation,
            self.configure.clone(),
        );
        let picker = self
            .presentation
            .surface(dialog(title, open))
            .with_variants(variants)
            .flush(!self.presentation.sheet())
            .return_focus(state.picker().return_focus(invoker))
            .hide_title(true)
            .content(move || content.call(()));
        (open, picker)
    }

    /// The text editor over the typed draft of the date.
    fn editor(
        &self,
        semantics: ControlSemantics,
        state: DateFieldApi<CalendarDate>,
        error_ref: NodeRef,
    ) -> crate::TextInput {
        let (locale, format) = (use_locale(), self.format);
        let display = self.custom_format.clone();
        let draft = state.editor(move |date| {
            display.as_ref().map_or_else(
                || locale.get().format_date(date, format.get()),
                |format| format(date),
            )
        });
        let inputs = EditorInputs {
            semantics,
            placeholder: self.placeholder,
            value: self.value,
            custom_format: self.custom_format.clone(),
        };
        let input_ref = node_ref();
        date_editor(inputs, state, draft, error_ref, input_ref).node_ref(input_ref)
    }
}

/// The button beside the editor that opens the picker.
struct Toggle {
    label: Value<String>,
    button: NodeRef,
    disabled: Option<Value<bool>>,
}

impl Toggle {
    fn view(self, size: Value<ControlSize>) -> crate::Button {
        button(self.label)
            .variant(ButtonVariant::Ghost)
            .size(size)
            .disabled(self.disabled.unwrap_or_else(|| false.into_value()))
            .hide_label(true)
            .icon(icon("calendar"))
            .node_ref(self.button)
    }
}

fn date_diagnostic(
    state: DateFieldApi<CalendarDate>,
    locale: Value<kivact_core::i18n::Locale>,
    reference: NodeRef,
) -> Node {
    let format = message("date.error.format", "Use YYYY-MM-DD");
    let missing = message("date.error.invalid", "This date does not exist");
    let bounds = message("date.error.bounds", "Date is outside the allowed range");
    kivact_core::view::text(move || match state.typed().get() {
        TypedText::Editing {
            text,
            check: TextCheck::Rejected,
        } if !text.trim().is_empty() => {
            if locale.get().parse_date(&text).is_some() {
                bounds.get()
            } else if iso_shaped(&text) {
                missing.get()
            } else {
                format.get()
            }
        }
        _ => String::new(),
    })
    .node_ref(reference)
    .role(kivact_core::view::Role::Status)
    .live_region(kivact_core::view::LiveRegion::Polite)
    .hidden(move || !state.is_invalid().get())
    .style(
        kivact_core::style::style()
            .font_size(12)
            .color(kivact_core::style::color::DANGER),
    )
}
fn iso_shaped(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 10
        && matches!(bytes[4], b'-' | b'/')
        && bytes[7] == bytes[4]
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
}

/// Own the typed date, its checks and the picker in one date field.
fn date_controller(
    value: Signal<Option<CalendarDate>>,
    valid: Option<Signal<bool>>,
    min: Value<Option<CalendarDate>>,
    max: Value<Option<CalendarDate>>,
    locale: Value<kivact_core::i18n::Locale>,
) -> (DateFieldApi<CalendarDate>, Value<String>) {
    let announcement = kivact_core::state::signal(String::new());
    let chosen = message("calendar.chosen", "Date selected");
    let options = DateFieldOptions::new(
        move |text: &str| locale.get().parse_date(text),
        move |date: CalendarDate| {
            min.get().is_none_or(|min| date >= min) && max.get().is_none_or(|max| date <= max)
        },
    )
    .valid(valid)
    .on_write(move |next: Option<CalendarDate>| {
        if let Some(date) = next {
            announcement.set(format!("{}: {date}", chosen.get_untracked()));
        }
    });
    (use_date_field(value, options), announcement.into_value())
}

/// Compose the configured calendar or date-wheel presentation.
fn date_picker(
    selected: Signal<Option<CalendarDate>>,
    min: Value<Option<CalendarDate>>,
    max: Value<Option<CalendarDate>>,
    week_start: Option<Value<Weekday>>,
    presentation: DatePresentation,
    configure: Option<&Rc<dyn Fn(Calendar) -> Calendar>>,
) -> View {
    let mut picker = calendar(selected).min(min).max(max).autofocus(true);
    if let Some(day) = week_start {
        picker = picker.week_start(day);
    }
    if let Some(configure) = configure {
        picker = configure(picker);
    }
    if presentation.sheet() {
        crate::date_parts::sheet::panel(selected, picker).into_view()
    } else {
        picker.into_view()
    }
}

type DateFormat = Rc<dyn Fn(CalendarDate) -> String>;
struct EditorInputs {
    semantics: ControlSemantics,
    placeholder: Value<String>,
    value: Signal<Option<CalendarDate>>,
    custom_format: Option<DateFormat>,
}
/// Render the date editor with its canonical typed draft, diagnostics and picker commands.
fn date_editor(
    inputs: EditorInputs,
    state: DateFieldApi<CalendarDate>,
    draft: Signal<String>,
    error_ref: NodeRef,
    input_ref: NodeRef,
) -> crate::TextInput {
    let EditorInputs {
        semantics,
        placeholder,
        value,
        custom_format,
    } = inputs;
    let marked = semantics.is_invalid();
    semantics
        .give_to(text_input(draft))
        .with_node(|node| node.described_by(error_ref))
        .placeholder(placeholder)
        .invalid(move || {
            let unchecked = matches!(
                state.typed().get(),
                TypedText::Editing {
                    check: TextCheck::Unchecked,
                    ..
                }
            );
            (!unchecked && marked.get()) || state.is_invalid().get()
        })
        .forward_keys(vec![Key::ArrowDown])
        .on_key(move |event: KeyEvent| {
            if event.key() == Key::ArrowDown {
                state.picker().show(DatePanel::Date, input_ref);
                Handled::Yes
            } else {
                Handled::No
            }
        })
        .on_commit(move |text| {
            if let Some(date) = value.get_untracked().filter(|date| {
                custom_format
                    .as_ref()
                    .is_some_and(|format| format(*date) == text)
            }) {
                state.pick(date);
            } else {
                state.commit(text);
            }
        })
}

fn picker_content(
    value: Signal<Option<CalendarDate>>,
    state: DateFieldApi<CalendarDate>,
    min: Value<Option<CalendarDate>>,
    max: Value<Option<CalendarDate>>,
    week_start: Option<Value<Weekday>>,
    presentation: DatePresentation,
    configure: Option<Rc<dyn Fn(Calendar) -> Calendar>>,
) -> kivact_core::view::ViewFn {
    kivact_core::view::ViewFn::from(move |()| {
        let selected = binding(value, move |next| match next {
            Some(date) => {
                if presentation.sheet() {
                    state.pick_in_place(date)
                } else {
                    state.pick(date)
                }
            }
            None => state.clear(),
        });
        let picker = date_picker(
            selected,
            min,
            max,
            week_start,
            presentation,
            configure.as_ref(),
        );
        if presentation.sheet() {
            kivact_core::view::column((
                picker,
                button(message("date.save", "Save")).on_press(move || state.picker().hide()),
            ))
            .into_view()
        } else {
            picker
        }
    })
}

fn date_layout(
    root: Node,
    field: crate::TextInput,
    picker: View,
    error: Node,
    announcement: Value<String>,
    variants: &kivact_core::view::Variants,
) -> Node {
    fills_group(root)
        .child(with_recipe_style(
            joined_row(vec![field.into_view(), picker]),
            |r: &DateInputTheme| r.root_recipe(),
            variants,
            PartState::default,
        ))
        .child(error)
        .child(
            kivact_core::view::node()
                .role(kivact_core::view::Role::Status)
                .name(announcement)
                .live_region(kivact_core::view::LiveRegion::Polite),
        )
}
