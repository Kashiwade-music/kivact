//! Role: The caret keys of a read-only code block.
use kivact_core::custom::{EditContext, EditOutcome, EditRequest, EditState};
use kivact_core::view::Key;
use kivact_interaction::text_edit_policy;

/// The keys of read-only code: Home, End and the arrows move by the rows on
/// screen; everything else follows the editor's own policy.
pub(super) fn code_keys(
    state: &mut EditState,
    request: EditRequest,
    use_context: &EditContext,
) -> EditOutcome {
    let EditRequest::Key { key, modifiers } = request else {
        return text_edit_policy(state, request, use_context);
    };
    if modifiers.ctrl || modifiers.meta || modifiers.alt {
        return text_edit_policy(state, request, use_context);
    }
    let caret = state.caret();
    let to = use_context
        .line_of(state, caret)
        .and_then(|line| match key {
            Key::Home => Some(use_context.line_range(state, line)?.start),
            Key::End => Some(use_context.line_range(state, line)?.end),
            Key::ArrowUp if line == 0 => Some(0),
            Key::ArrowDown if line + 1 == use_context.line_count(state)? => {
                Some(state.value().len())
            }
            Key::ArrowUp | Key::ArrowDown => {
                let next = if key == Key::ArrowUp {
                    line - 1
                } else {
                    line + 1
                };
                use_context.offset_at(
                    state,
                    next,
                    state.goal_x().or_else(|| use_context.x_of(state, caret))?,
                )
            }
            _ => None,
        });
    match to {
        Some(to) => {
            let vertical = matches!(key, Key::ArrowUp | Key::ArrowDown);
            match state
                .goal_x()
                .or_else(|| use_context.x_of(state, caret))
                .filter(|_| vertical)
            {
                Some(goal) => state.move_vertically(to, modifiers.shift, goal),
                None => state.move_to(to, modifiers.shift),
            }
            EditOutcome::Done
        }
        None => text_edit_policy(state, request, use_context),
    }
}
