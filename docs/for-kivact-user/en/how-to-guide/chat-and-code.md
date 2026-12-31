# Show conversations and source code

[日本語](../../jp/how-to-guide/chat-and-code.md)

Use `kivact::ui` for chat and code in every kit theme. The application owns the
messages, draft and response task. The components supply semantics, editing,
scroll following and clipboard feedback.

## Keep a conversation at its latest message

```rust,no_run
use kivact::prelude::*;
use kivact::ui::{chat_bubble, chat_composer, chat_message, chat_thread, ChatMessageStatus, ChatSender};

#[component]
fn conversation() -> impl Element {
    let draft = signal(String::new());
    let messages = signal(vec!["Welcome!".to_owned()]);
    let history = for_index(messages, |_, message| {
        chat_message(chat_bubble(text(message)))
            .author("Ada")
            .sender(ChatSender::Assistant)
            .time("10:42")
            .status(ChatMessageStatus::Read)
    });
    chat_thread(history)
        .name("Conversation")
        .composer(chat_composer(draft).on_submit(move |message| {
            messages.update(|items| items.push(message));
        }))
        .style(style().width(480).height(360))
}
```

`chat_thread` is a `Role::Log`. Give it a bounded height. It follows appended
content until the reader scrolls away, and its “Jump to latest” action resumes
following. `.start_button(true)` adds a button to the first message,
and `.button_variant(..)` and `.button_size(..)` set the look of both.
When prepending earlier history, pass `.history_revision(version)`: the value is
the history dataset's version, changed in the same update as that prepend. It
preserves the reader's visual anchor without forcing them to the end.

To move the log yourself, make its handle with `interaction::use_chat_thread()`
and pass it with `.api(thread)`; a part inside the log gets it from
`ui::use_chat_thread_context()`. `thread.scroll_to_start()`, `scroll_to_end()` and
`scroll_to_item(id)` move it, where an item is a `chat_thread_item(id, content)`.
`can_scroll_to_start()`, `can_scroll_to_end()` and `visible_items()` are values to
read in the view, and `viewport_ref()` is the scrolling viewport. An item with
`.scroll_anchor(true)`, usually what the user sent, goes to the start of the view
when it joins the log, and the answer grows below it.

`chat_message(content)` lays out one message: `.avatar(..)` beside it, `.author(..)`
and `.header(..)` above it, and `.time(..)`, `.status(..)` and `.footer(..)` below it.
Its content is usually one or more `chat_bubble(..)`, but can be any view.
`.sender(..)` is the participant's role, which also gives the side of the thread;
`.align(..)` overrides the side.

`chat_bubble(content)` takes a string or a view. `.reactions(..)` and `.actions(..)` sit
over its edge (`.reactions_side(..)`, `.reactions_align(..)`), `.group(..)` tells a theme
that bubbles belong together, and `.on_press(..)` makes the bubble a
keyboard-accessible button.

Show `typing_indicator()` while awaiting a response. `chat_thread.streaming(..)`
shows the same indicator after the message history, and `.loading_top(..)` shows
earlier-history loading at the top.

## Submit a draft

The composer trims a nonempty draft, clears its signal and invokes `on_submit`.
Enter sends; Shift+Enter inserts a newline. IME composition consumes Enter before
submission. Up and Down at the draft's edges recall submitted text and restore
the unfinished draft; `.history(false)` turns recall off.

Use `.stop_shown(responding).on_stop(..)` while a response task is running. The
application cancels its task in the stop handler. `.disabled(..)` disables the
input and its actions. Header context, header actions, footer actions, send
actions and drawer slots accept arbitrary views. `.status(..)` accepts a
`ComposerStatus::Error` or `Warning`, placed by `.status_position(..)`.

## Display selectable source and copy it

```rust,no_run
use kivact::prelude::*;
use kivact::style::StyledRange;
use kivact::ui::{code_block, highlighter};

#[component]
fn snippet() -> impl Element {
    let code = signal("fn main() {}\n".to_owned());
    code_block(code)
        .title("main.rs")
        .language("Rust")
        .line_numbers(true)
        .wrap(true)
        .highlight(highlighter((), |_, line, inside_comment: &bool| {
            let comment = *inside_comment || line.starts_with("/*");
            let ranges = if comment {
                vec![StyledRange {
                    range: 0..line.len(),
                    style: style().color(color::TEXT_MUTED),
                }]
            } else {
                Vec::new()
            };
            (ranges, comment && !line.ends_with("*/"))
        }))
        .max_height(240)
}
```

The source remains one read-only native text box: readers can select, navigate
and copy text with ordinary editing shortcuts. The copy button writes the whole
current source and confirms success temporarily. `.on_copy(..)` observes the
request; the component performs the clipboard write.

`highlighter(content, f)` gives `.highlight(..)` the `TextEditing::line_styles` contract: the pure
callback gets content, one source line without its break, and the previous
line's parser state. It returns styled byte ranges and the next state. The first
state is `Default`. For Rust code use the ready-made
`.highlight(syntax_highlighter(rust_tokens))`, which draws the tokens in the theme's
syntax colors; other languages take their own token function or a kit's.
`.language(..)` is a display label.

`.line_numbers(..)`, `.start_line(..)`, `.wrap(..)`, `.highlight_lines(..)`,
`.added_lines(..)`, `.removed_lines(..)` and `.copy_button(..)` accept reactive values.
For the text of a unified diff, `diff_lines(text)` returns the code without its signs
and the numbers of the added and removed lines.

`.collapsible(true)` folds a block that is longer than `.collapsible_threshold(..)` lines;
`.open(binding)` lets the application open and close it. With `.collapsed_height(..)`
the first lines stay visible above a "Show more" button. `.icon(..)`, `.title(..)` and
`.actions(..)` fill the header, `.footer(..)` the row below the code. A block with
neither a title nor a language has no header, and its buttons float over the code.

## Change appearance

Each component accepts `.variant(value)` and sends it to its recipes through
`Look`. `kivact::ui::theme` has the `ChatThreadTheme`, `ChatMessageTheme`,
`TypingIndicatorTheme`, `ChatComposerTheme` and `CodeBlockTheme` tables. Recipes
return style; view slots supply content. The `typing_indicator::PERIOD_MS_VAR`
variable sets the typing timing, and `code_block::FONT_SIZE`,
`code_block::LINE_HEIGHT` and `code_block::COPY_FEEDBACK_MS_VAR` set the code font
size, line height and copy-feedback duration. Use the same code metrics
for the editor and gutter when replacing recipes.
