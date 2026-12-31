//! Role: One-time-code input: slots drawn over one hidden native text edit.

use crate::recipe_parts::{animated, disabled, field_fill, focus_ring, invalid_ring};
use crate::{DESTRUCTIVE, FOREGROUND, INPUT};
use kivact::component;
use kivact::custom::{Caller, TextSession};
use kivact::interaction::use_text_edit;
use kivact::motion::{Easing, Keyframe, Transition, looping};
use kivact::state::{Callback, IntoValue, Signal, Value, binding, memo, signal};
use kivact::style::{Align, Color, Justify, Position, Style, Theme, ThemeMode, style, use_theme};
use kivact::view::{IntoView, Node, Role, View, ViewFn, icon, node, node_ref, row, show, text};
use std::ops::Range;

/// The characters an [`InputOtp`] accepts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum OtpPattern {
    /// `0-9` only.
    #[default]
    Digits,
    /// ASCII letters and digits.
    Alphanumeric,
}

impl OtpPattern {
    fn accepts(self, c: char) -> bool {
        match self {
            OtpPattern::Digits => c.is_ascii_digit(),
            OtpPattern::Alphanumeric => c.is_ascii_alphanumeric(),
        }
    }
}

/// A code input with one slot per character (`InputOTP`).
///
/// A code input of `length` characters bound to `value`. A single hidden
/// native text edit takes the typing, so caret, selection, paste and IME stay
/// native; the slots show its characters and light up where the caret is, or
/// all of a selection.
/// Name it with `.label(..)`, or with a [`field`](kivact::ui::field) around
/// it. Split the slots with `.groups(..)`, with another mark than a minus
/// between them from `.separator(..)`, and accept letters with `.pattern(..)`.
/// `.on_complete(..)` gets the code when its last slot is filled, once for each
/// time it becomes full. `.invalid(true)` marks a wrong code.
///
/// ```no_run
/// use kivact::prelude::*;
/// use kivact_ui_basic as basic;
///
/// fn verify() -> impl IntoView {
///     let code = signal(String::new());
///     basic::input_otp(code, 6usize)
///         .label("Verification code")
///         .groups([3, 3])
///         .on_complete(move |code| println!("{code}"))
/// }
/// ```
#[component]
pub fn input_otp(
    value: Signal<String>,
    length: usize,
    label: Option<Value<String>>,
    groups: Option<Vec<usize>>,
    #[prop(default = OtpPattern::Digits)] pattern: OtpPattern,
    on_complete: Option<Callback<String>>,
    separator: Option<ViewFn>,
    #[caller] caller: Caller,
) -> impl Element {
    let length = length.max(1);
    let groups = split_groups(&groups.unwrap_or_default(), length);
    let invalid = caller.invalid().unwrap_or_else(|| false.into_value());
    let off = caller.disabled().unwrap_or_else(|| false.into_value());
    let name = label
        .or_else(|| caller.name())
        .unwrap_or_else(|| String::new().into_value());
    let current = value.into_value();
    let filtered = accepted_value(value, current, pattern, length, on_complete);
    let editor_ref = node_ref();
    let focused = editor_ref.focused();
    let session = signal(TextSession::caret_at(0));
    let active = memo(move || {
        let session = session.get();
        focused
            .get()
            .then(|| current.with(|text| lit_slots(text, &session, length)))
    });
    let editor = node()
        .node_ref(editor_ref)
        .name(name)
        .part(
            use_text_edit(filtered)
                .max_length(length)
                .on_selection_change(move |at: TextSession| session.set(at))
                .control(),
        )
        .invalid(invalid)
        .disabled(off)
        .style(over_the_slots());
    let mut cells: Vec<View> = Vec::new();
    let mut start = 0;
    for size in groups {
        if start > 0 {
            cells.push(separator_between(separator.as_ref()).into_view());
        }
        let slots = (start..start + size).map(|at| {
            slot(Slot {
                glyph: memo(move || current.with(|text| text.chars().nth(at)).map(String::from)),
                active: memo(move || {
                    active.with(|lit| lit.as_ref().is_some_and(|lit| lit.contains(&at)))
                }),
                invalid,
                first: at == start,
            })
        });
        cells.push(
            row(slots.collect::<Vec<_>>())
                .style(move || group_style(&use_theme().get(), invalid.get()))
                .into_view(),
        );
        start += size;
    }
    node()
        .role(Role::Group)
        .base_style(move || {
            let s = style().position(Position::Relative).flex_shrink(0.0);
            if off.get() {
                s.merge(&disabled(&use_theme().get()))
            } else {
                s
            }
        })
        .child(row(cells).style(style().align_items(Align::Center)))
        .child(editor)
}

/// The place of the editor: unseen, over all the slots.
fn over_the_slots() -> Style {
    style()
        .position(Position::Absolute)
        .inset(0)
        .opacity(0.0)
        .caret_color(Color::TRANSPARENT)
}

/// The slots a focused input lights: those of the selected characters, or the
/// one at the caret, which is the last one behind a full code.
fn lit_slots(text: &str, session: &TextSession, length: usize) -> Range<usize> {
    let slot_at = |byte: usize| {
        text.char_indices()
            .take_while(|(start, _)| *start < byte)
            .count()
    };
    let selection = session.selection();
    let (start, end) = (slot_at(selection.start), slot_at(selection.end));
    if start < end {
        return start..end;
    }
    let at = start.min(length - 1);
    at..at + 1
}

/// What stands between two groups: the caller's view, else a `minus`.
fn separator_between(own: Option<&ViewFn>) -> Node {
    let mark = match own {
        Some(own) => own.call(()),
        None => icon("minus").into_view(),
    };
    node()
        .role(Role::Separator)
        .child(mark)
        .style(style().color(FOREGROUND))
}

/// `has-aria-invalid:ring-1 ring-destructive/20` (`/40` in the dark): the ring
/// around a group of slots in error.
fn group_style(theme: &Theme, invalid: bool) -> Style {
    if invalid {
        style().outline(1.0, invalid_ring(theme.mode() == ThemeMode::Dark))
    } else {
        style()
    }
}

/// Split `length` slots into the sizes of `groups`, the last group taking
/// the rest. Sizes beyond the length are cut off.
fn split_groups(groups: &[usize], length: usize) -> Vec<usize> {
    let mut left = length;
    let mut out = Vec::new();
    for &size in groups.iter().filter(|s| **s > 0) {
        let size = size.min(left);
        if size == 0 {
            break;
        }
        out.push(size);
        left -= size;
    }
    if left > 0 {
        out.push(left);
    }
    out
}

/// What one character cell shows.
#[derive(Clone, Copy)]
struct Slot {
    glyph: Value<Option<String>>,
    /// Whether the caret is here, or the character is selected, while the input
    /// has the focus.
    active: Value<bool>,
    invalid: Value<bool>,
    /// Whether it is the first of its group.
    first: bool,
}

/// One character cell, with a blinking caret while it is active and empty.
fn slot(slot: Slot) -> Node {
    let Slot { glyph, active, .. } = slot;
    let waiting = memo(move || active.get() && glyph.with(Option::is_none));
    node()
        .child(text(move || glyph.get().unwrap_or_default()))
        .child(show(move || waiting.get(), caret))
        .style(move || slot_style(&use_theme().get(), slot))
}

/// `size-8 border-y border-r first:border-l text-xs`: neighbours share their
/// edges. The active slot draws its ring over them, in destructive while the
/// code is invalid.
fn slot_style(theme: &Theme, slot: Slot) -> Style {
    let invalid = slot.invalid.get();
    let s = animated(style())
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .size(32, 32)
        .flex_shrink(0.0)
        .font_size(12)
        .line_height(16.0 / 12.0)
        .color(FOREGROUND)
        .background(field_fill(theme.mode() == ThemeMode::Dark))
        .border(1, INPUT);
    let s = if slot.active.get() {
        s.z_index(10).merge(&focus_ring(theme))
    } else {
        s
    };
    let s = match (invalid, slot.active.get()) {
        (true, true) => s
            .border_color(DESTRUCTIVE)
            .outline(1.0, invalid_ring(theme.mode() == ThemeMode::Dark)),
        (true, false) => s.border_color(DESTRUCTIVE),
        (false, _) => s,
    };
    if slot.first {
        s
    } else {
        s.border_left(0, Color::TRANSPARENT)
    }
}

/// `h-4 w-px animate-caret-blink`: the caret, steady with reduced motion.
fn caret() -> Node {
    let frames = [(0.0, 1.0), (0.2, 0.0), (0.5, 0.0), (0.7, 1.0), (1.0, 1.0)]
        .map(|(at, opacity)| Keyframe::new(at, opacity).easing(Easing::EaseOut));
    let blink = looping(1.0, 1.0, Transition::keyframes(frames, 1000), true);
    node().style(move || {
        style()
            .size(1, 16)
            .background(FOREGROUND)
            .opacity(blink.get())
    })
}

fn accepted_value(
    value: Signal<String>,
    current: Value<String>,
    pattern: OtpPattern,
    length: usize,
    complete: Option<Callback<String>>,
) -> Signal<String> {
    binding(current, move |typed: String| {
        let kept: String = typed
            .chars()
            .filter(|c| pattern.accepts(*c))
            .take(length)
            .collect();
        // An edit of a full code does not fill it again.
        let was_open = current.with_untracked(|text| text.chars().count()) < length;
        value.set(kept.clone());
        if was_open
            && kept.chars().count() == length
            && let Some(complete) = complete
        {
            complete.call(kept);
        }
    })
}
