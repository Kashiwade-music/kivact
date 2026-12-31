//! Role: The file input component and its use of the native file dialog.

use crate::button_group::look::ButtonGroupMemberKind;
use crate::control_scope::{control_disabled, control_invalid};
use crate::control_semantics::ControlSemantics;
use crate::control_size::{ControlSize, default_control_size};
use crate::file_input::look::{FileInputState, FileInputTheme};
use crate::layer::{with_base_recipe_style, with_recipe_style};
use crate::text_input::look::{TextInputState, TextInputTheme};
use kivact_core::custom::Caller;
use kivact_core::i18n::message;
use kivact_core::platform::{FileDialog, pick_file};
use kivact_core::state::{IntoValue, Signal, Value, memo, signal};
use kivact_core::task::spawn;
use kivact_core::view::{node, node_ref, text};
use kivact_macros::component;
use std::path::PathBuf;

/// A one-line control that picks one file with the native file dialog.
///
/// `value` is the path of the chosen file, `None` without one. A click, Enter
/// or Space opens the dialog; choosing a file writes its path, and closing
/// the dialog leaves the value as it is. Set the signal to `None` to clear
/// the control. The box is that of the theme's text input, and the control
/// shows the file's name without its folder.
///
/// Name it with `.label(..)`, or with [`field`](crate::field).
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact::ui::file_input;
/// use std::path::PathBuf;
///
/// fn picture() -> impl IntoView {
///     let picture = signal(None::<PathBuf>);
///     field(
///         "Picture",
///         file_input(picture).filters([("Images", ["png", "jpg"])]),
///     )
/// }
/// ```
///
/// Setters: `filters` (the kinds of files the dialog offers: a label and
/// file extensions without the dot), `button_label` (default the message
/// `file_input.choose`, "Choose File"), `placeholder` (default the message
/// `file_input.empty`, "No file chosen") and `size` (by default that of the
/// group around it). For files dropped by the pointer or several files, use
/// [`dropzone`](crate::dropzone).
#[component]
pub fn file_input(
    value: Signal<Option<PathBuf>>,
    label: Option<Value<String>>,
    #[prop(default = message("file_input.choose", "Choose File").into_value())] button_label: Value<
        String,
    >,
    #[prop(default = message("file_input.empty", "No file chosen").into_value())]
    placeholder: Value<String>,
    #[prop(default = FileFilters::default())] filters: FileFilters,
    size: Option<Value<ControlSize>>,
    #[caller] caller: Caller,
) -> impl Element {
    let own = ControlSemantics::of(&caller, label);
    let semantics = own.beside_caller("file_input", &caller);
    let name = (own.name.or(semantics.name)).unwrap_or_else(|| "".into_value());
    let invalid = control_invalid(&caller).unwrap_or_else(|| false.into_value());
    let disabled = control_disabled(&caller).unwrap_or_else(|| false.into_value());
    let size = size.unwrap_or_else(default_control_size);
    let variants = caller.variants();
    let shown = memo(move || match value.get() {
        Some(path) => display_name(&path),
        None => placeholder.get(),
    });
    let behavior = kivact_interaction::use_button()
        .control()
        .map_state(move |input| FileInputState {
            input,
            size: size.get(),
            invalid: invalid.get(),
            chosen: value.get().is_some(),
        });
    let state = behavior.state();
    let (reference, picking) = (node_ref(), signal(false));
    let root = node()
        .part(behavior)
        .description(shown)
        .node_ref(reference)
        .on_press(move || {
            if disabled.get_untracked() || picking.get_untracked() {
                return;
            }
            picking.set(true);
            let request = FileDialog {
                title: name.get_untracked(),
                filters: filters.0.clone(),
                ..FileDialog::default()
            };
            spawn(async move {
                let picked = pick_file(request).await;
                picking.set(false);
                reference.restore_focus();
                if let Some(path) = picked?
                    && !disabled.get_untracked()
                {
                    value.set(Some(path));
                }
                Ok(())
            });
        });
    let root = with_base_recipe_style(
        semantics.give_to(root),
        |r: &TextInputTheme| r.root_recipe(),
        &variants,
        move || {
            let state = state.get();
            TextInputState {
                input: state.input,
                size: state.size,
                invalid: state.invalid,
            }
        },
    );
    let root = with_recipe_style(
        root,
        |r: &FileInputTheme| r.root_recipe(),
        &variants,
        move || state.get(),
    )
    .child((
        with_recipe_style(
            text(button_label),
            |r: &FileInputTheme| r.button_recipe(),
            &variants,
            move || state.get(),
        ),
        with_recipe_style(
            text(shown),
            |r: &FileInputTheme| r.file_name_recipe(),
            &variants,
            move || state.get(),
        ),
    ));
    crate::button_group::joined(root, &variants, ButtonGroupMemberKind::Field)
}

/// The kinds of files a [`file_input`] offers. Made from a list of labels
/// with their file extensions, such as `[("Images", ["png", "jpg"])]`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileFilters(Vec<(String, Vec<String>)>);

impl<G, L, E, X> From<G> for FileFilters
where
    G: IntoIterator<Item = (L, E)>,
    L: Into<String>,
    E: IntoIterator<Item = X>,
    X: Into<String>,
{
    fn from(filters: G) -> Self {
        Self(
            filters
                .into_iter()
                .map(|(label, extensions)| {
                    let extensions = extensions.into_iter().map(Into::into).collect();
                    (label.into(), extensions)
                })
                .collect(),
        )
    }
}

/// The name of the file at `path` without its folder.
fn display_name(path: &std::path::Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}
