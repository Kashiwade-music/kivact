//! Catalog page of Code Block: headers, line numbers, marks, sizes and streaming.

use crate::{highlight, samples};
use catalog_shell::{Example, Page, PreviewAlign};
use kivact::platform::{FileDialog, save_file};
use kivact::prelude::*;
use kivact::style::StyledRange;
use kivact::ui::{
    ChatSender, CodeBlock, Highlighter, card, chat_bubble, chat_message, code_block, copy_button,
    diff_lines, highlighter, rust_tokens, syntax_highlighter,
};
use kivact::view::{ReadingDirection, provide_direction, rich_text, span};
use kivact_ui_basic as basic;
use kivact_ui_basic::{CodeBlockSize, CodeBlockVariant};
use std::time::Duration;

pub(crate) fn page() -> Page {
    let page = Page::new("code-block", "Code Block", "Components", include_str!("code_block.rs"))
        .description("Displays code with line numbers, highlighted and changed lines, syntax colors and a copy button.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::{code_block, rust_tokens, syntax_highlighter};\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill);
    app_state(combinations(in_context(lines_and_height(basics(page)))))
}

/// Plain code, line numbers, the header, tones and a diff.
fn basics(page: Page) -> Page {
    page
        .example(
            Example::new(
                "plain",
                "Plain",
                "The code is a read-only text box: select a part of it and press Ctrl+C.",
                plain,
            )
            .wide(),
        )
        .example(
            Example::new(
                "wrap",
                "Wrap",
                "wrap(true) breaks long lines at the width of the block.",
                wrapped,
            )
            .wide(),
        )
        .example(
            Example::new(
                "line-numbers",
                "Line Numbers",
                "line_numbers(true) numbers the lines. highlight takes syntax_highlighter with a tokenizer for the language.",
                line_numbers,
            )
            .wide(),
        )
        .example(
            Example::new(
                "header",
                "Header",
                "title and icon make a header, with the copy button at its end.",
                header,
            )
            .wide(),
        )
        .example(
            Example::new(
                "actions",
                "Actions",
                "actions adds icon buttons before the copy button. They are extra small on their own.",
                with_actions,
            )
            .wide(),
        )
        .example(
            Example::new(
                "destructive",
                "Destructive",
                "CodeBlockVariant::Destructive shows a failure.",
                destructive,
            )
            .wide(),
        )
        .example(
            Example::new(
                "diff",
                "Diff",
                "diff_lines reads a diff; added_lines and removed_lines mark its lines.",
                diff,
            )
            .wide(),
        )
}

/// Marked lines, long code, syntax colors and the small size.
fn lines_and_height(page: Page) -> Page {
    page
        .example(
            Example::new(
                "highlighted-lines",
                "Highlighted Lines",
                "highlight_lines takes line numbers, counted from one.",
                highlighted_lines,
            )
            .wide(),
        )
        .example(
            Example::new(
                "height",
                "Height",
                "Code higher than max_height scrolls, with a fade at the edges that have more.",
                height,
            )
            .wide(),
        )
        .example(
            Example::new(
                "show-more",
                "Show More",
                "collapsible with a collapsed_height keeps that much of the code and adds a button below.",
                show_more,
            )
            .wide(),
        )
        .example(
            Example::new(
                "show-more-height",
                "Show More with Max Height",
                "max_height limits the expanded code.",
                show_more_height,
            )
            .wide(),
        )
        .example(
            Example::new(
                "highlighting",
                "Syntax Highlighting",
                "The colors come from the theme's syntax variables.",
                highlighting,
            )
            .wide(),
        )
        .example(
            Example::new(
                "empty",
                "Empty",
                "An empty block keeps the height of one line.",
                empty,
            )
            .wide(),
        )
        .example(
            Example::new(
                "small",
                "Small",
                "CodeBlockSize::Sm is 12 px code with less padding.",
                small,
            )
            .wide(),
        )
}

/// Code in a trace and in prose, and details of its lines and header.
fn in_context(page: Page) -> Page {
    page
        .example(
            Example::new(
                "small-destructive",
                "Small Destructive",
                "Pass both variants for a small failure.",
                small_destructive,
            )
            .wide(),
        )
        .example(
            Example::new(
                "trace",
                "Trace",
                "A small block as the detail of a trace line.",
                in_trace,
            )
            .wide(),
        )
        .example(
            Example::new(
                "typeset",
                "Typeset",
                "Between paragraphs of text.",
                typeset,
            )
            .wide(),
        )
        .example(
            Example::new(
                "wrap-line-numbers",
                "Wrap and Line Numbers",
                "A wrapped line has one number.",
                wrap_line_numbers,
            )
            .wide(),
        )
        .example(
            Example::new(
                "start-line",
                "Start Line",
                "start_line is the number of the first line.",
                start_line,
            )
            .wide(),
        )
        .example(
            Example::new(
                "diff-wrap",
                "Diff, Wrap and Highlighting",
                "A mark covers every row of a wrapped line.",
                diff_wrap,
            )
            .wide(),
        )
        .example(
            Example::new(
                "header-edges",
                "Header Edges",
                "Without a header the copy button appears over the code while the pointer or the focus is in the block. A long title is cut.",
                header_edges,
            )
            .wide(),
        )
}

/// Options together, streamed code and more languages.
fn combinations(page: Page) -> Page {
    page
        .example(
            Example::new(
                "single-line",
                "Single Line and Empty",
                "The smallest blocks.",
                single_line,
            )
            .wide(),
        )
        .example(
            Example::new(
                "small-combinations",
                "Small Combinations",
                "Small blocks with marks and with high line numbers.",
                small_combinations,
            )
            .wide(),
        )
        .example(
            Example::new(
                "streaming",
                "Streaming",
                "The code is a signal, so it can grow. The copy button is disabled until the code is complete.",
                streaming,
            )
            .wide(),
        )
        .example(
            Example::new(
                "markdown",
                "Markdown",
                "An answer whose code fences become code blocks.",
                markdown,
            )
            .wide(),
        )
        .example(
            Example::new(
                "languages",
                "Languages",
                "syntax_highlighter takes any tokenizer; highlighter styles lines by hand, here for terminal colors.",
                languages,
            )
            .wide(),
        )
        .example(
            Example::new(
                "card-dialog",
                "Card and Dialog",
                "Inside other surfaces.",
                card_and_dialog,
            )
            .wide(),
        )
        .example(
            Example::new(
                "message",
                "Chat Answer",
                "In a message of a conversation.",
                chat_answer,
            )
            .wide(),
        )
}

/// Tabs, dialogs, messages, right-to-left pages and signals.
fn app_state(page: Page) -> Page {
    page.example(Example::new("tabs", "Tabs", "One block for each file.", file_tabs).wide())
        .example(
            Example::new(
                "rtl",
                "RTL",
                "The header follows the reading direction; the code stays left to right.",
                rtl,
            )
            .wide(),
        )
        .example(
            Example::new(
                "reactive",
                "Reactive source",
                "Kivact only: the code follows a text area.",
                reactive,
            )
            .wide(),
        )
}

/// The colors of the TypeScript samples.
fn script() -> Highlighter {
    syntax_highlighter(highlight::script)
}

/// A column of blocks.
fn stack(children: impl IntoView) -> impl IntoView {
    column(children).style(style().width(pct(100)).gap(16))
}

// example: plain
fn plain() -> impl IntoView {
    code_block(samples::BUILD).copy_button(false)
}
// end example

// example: wrap
fn wrapped() -> impl IntoView {
    code_block(samples::ERROR).copy_button(false).wrap(true)
}
// end example

// example: line-numbers
fn line_numbers() -> impl IntoView {
    code_block(samples::SOURCE)
        .copy_button(false)
        .highlight(script())
        .line_numbers(true)
}
// end example

// example: header
fn header() -> impl IntoView {
    code_block(samples::INSTALL)
        .title("Terminal")
        .icon(icon("terminal"))
}
// end example

// example: actions
fn with_actions() -> impl IntoView {
    let wrap = signal(false);
    code_block(samples::SOURCE)
        .title("app/api/chat/route.ts")
        .highlight(script())
        .line_numbers(true)
        .wrap(wrap)
        .actions((
            icon_button("wrap-text", "Wrap lines")
                .variant(ButtonVariant::Ghost)
                .on_press(move || wrap.update(|wrap| *wrap = !*wrap)),
            icon_button("download", "Download")
                .variant(ButtonVariant::Ghost)
                .on_press(|| {
                    spawn(async {
                        let file = save_file(FileDialog {
                            file_name: Some("route.ts".to_owned()),
                            ..FileDialog::default()
                        })
                        .await?;
                        if let Some(path) = file {
                            std::fs::write(path, samples::SOURCE)?;
                        }
                        Ok(())
                    });
                }),
        ))
}
// end example

// example: destructive
fn destructive() -> impl IntoView {
    code_block(samples::ERROR)
        .variant(CodeBlockVariant::Destructive)
        .title("Error")
        .wrap(true)
}
// end example

// example: diff
fn diff() -> impl IntoView {
    let diff = diff_lines(samples::GREETING_DIFF);
    code_block(diff.code)
        .copy_button(false)
        .title("components/greeting.tsx")
        .highlight(script())
        .line_numbers(true)
        .added_lines(diff.added)
        .removed_lines(diff.removed)
}
// end example

// example: highlighted-lines
fn highlighted_lines() -> impl IntoView {
    code_block(samples::SOURCE)
        .copy_button(false)
        .highlight(script())
        .line_numbers(true)
        .highlight_lines(vec![6, 7, 8, 9])
}
// end example

// example: height
fn height() -> impl IntoView {
    let log: Vec<String> = (0..40)
        .map(|n| format!("[{:02}] GET /api/chat 200 in {}ms", n + 1, 12 + n * 7 % 40))
        .collect();
    code_block(log.join("\n")).title("Logs").max_height(192)
}
// end example

// example: show-more
fn show_more() -> impl IntoView {
    code_block(samples::CHAT)
        .title("components/chat.tsx")
        .highlight(script())
        .line_numbers(true)
        .collapsible(true)
        .collapsed_height(256.0)
        .open(signal(false))
}
// end example

// example: show-more-height
fn show_more_height() -> impl IntoView {
    code_block(samples::CHAT)
        .title("components/chat.tsx")
        .highlight(script())
        .line_numbers(true)
        .collapsible(true)
        .collapsed_height(256.0)
        .open(signal(false))
        .max_height(384)
}
// end example

// example: highlighting
fn highlighting() -> impl IntoView {
    code_block(samples::SOURCE)
        .title("app/api/chat/route.ts")
        .icon(icon("file-code"))
        .highlight(script())
        .line_numbers(true)
}
// end example

// example: empty
fn empty() -> impl IntoView {
    code_block("").copy_button(false)
}
// end example

// example: small
fn small() -> impl IntoView {
    code_block(samples::INSTALL)
        .variant(CodeBlockSize::Sm)
        .title("pnpm add ai @ai-sdk/react zod")
        .icon(icon("terminal"))
        .wrap(true)
}
// end example

// example: small-destructive
fn small_destructive() -> impl IntoView {
    code_block(samples::ERROR)
        .variant(CodeBlockSize::Sm)
        .variant(CodeBlockVariant::Destructive)
        .copy_button(false)
        .wrap(true)
}
// end example

// example: trace
fn in_trace() -> impl IntoView {
    let output = |code: &'static str| {
        code_block(code)
            .variant(CodeBlockSize::Sm)
            .copy_button(false)
            .wrap(true)
            .max_height(256)
    };
    basic::trace((
        basic::trace_line("Ran pnpm add ai @ai-sdk/react zod")
            .icon(icon("terminal"))
            .open(signal(true))
            .detail(move || output(samples::INSTALL)),
        basic::trace_line("Failed to run pnpm dev")
            .icon(icon("terminal"))
            .status(basic::TraceStatus::Error)
            .open(signal(true))
            .detail(move || output(samples::ERROR).variant(CodeBlockVariant::Destructive)),
    ))
}
// end example

// example: typeset
fn typeset() -> impl IntoView {
    let code = |name: &'static str| span(name).font_family("Geist Mono");
    column((
        text("Stream a response"),
        rich_text(vec![
            span("Create a route handler that calls "),
            code("streamText"),
            span(" and returns the stream to the client. The "),
            code("useChat"),
            span(" hook reads it on the other side."),
        ]),
        code_block(samples::SOURCE)
            .title("app/api/chat/route.ts")
            .icon(icon("file-code"))
            .highlight(script())
            .line_numbers(true),
        text("Then install the packages the route uses."),
        code_block("pnpm add ai @ai-sdk/react zod")
            .copy_button(false)
            .highlight(syntax_highlighter(highlight::shell)),
        text("The model streams text parts as they arrive, so the answer renders while it is written."),
    ))
    .style(style().width(pct(100)).max_width(672).font_size(16).line_height(1.5))
}
// end example

// example: wrap-line-numbers
fn wrap_line_numbers() -> impl IntoView {
    code_block(samples::CHAT)
        .copy_button(false)
        .title("components/chat.tsx")
        .highlight(script())
        .wrap(true)
        .line_numbers(true)
}
// end example

// example: start-line
fn start_line() -> impl IntoView {
    code_block(samples::MIDDLE)
        .copy_button(false)
        .title("app/dashboard/page.tsx")
        .highlight(script())
        .line_numbers(true)
        .start_line(995)
}
// end example

// example: diff-wrap
fn diff_wrap() -> impl IntoView {
    let diff = diff_lines(samples::PROJECTS_DIFF);
    code_block(diff.code)
        .copy_button(false)
        .title("app/api/projects/route.ts")
        .highlight(script())
        .wrap(true)
        .line_numbers(true)
        .start_line(12)
        .added_lines(diff.added)
        .removed_lines(diff.removed)
}
// end example

// example: header-edges
fn header_edges() -> impl IntoView {
    stack((
        code_block("console.log(\"title, no actions\")")
            .copy_button(false)
            .title("Title only"),
        code_block(samples::INSTALL),
        code_block("export default function Page() {}")
            .title("apps/web/app/(dashboard)/settings/organizations/[organizationId]/members/invitations/page.tsx")
            .icon(icon("file-code")),
    ))
}
// end example

// example: single-line
fn single_line() -> impl IntoView {
    let shell = || syntax_highlighter(highlight::shell);
    stack((
        code_block("pnpm dlx shadcn@latest add code-block")
            .title("Install")
            .highlight(shell()),
        code_block("").copy_button(false).title("output.log"),
        code_block("pnpm dev").copy_button(false).highlight(shell()),
    ))
}
// end example

// example: small-combinations
fn small_combinations() -> impl IntoView {
    let diff = diff_lines(samples::GREETING_DIFF);
    stack((
        code_block(diff.code)
            .variant(CodeBlockSize::Sm)
            .title("components/greeting.tsx")
            .highlight(script())
            .line_numbers(true)
            .added_lines(diff.added)
            .removed_lines(diff.removed),
        code_block(samples::SOURCE)
            .variant(CodeBlockSize::Sm)
            .copy_button(false)
            .highlight(script())
            .line_numbers(true)
            .start_line(995),
    ))
}
// end example

// example: streaming
/// A text of `length` bytes that is complete at first and streams on replay.
#[derive(Clone, Copy)]
struct Stream {
    length: usize,
    position: Signal<usize>,
}

impl Stream {
    fn new(length: usize) -> Self {
        Self {
            length,
            position: signal(length),
        }
    }

    fn is_running(self) -> bool {
        self.position.get() < self.length
    }

    /// The part of `text`, which starts at `offset` of the stream, that has arrived.
    fn arrived(self, text: &'static str, offset: usize) -> Value<String> {
        memo(move || {
            let end = self.position.get().saturating_sub(offset);
            text[..end.min(text.len())].to_owned()
        })
    }

    fn replay(self) {
        self.position.set(0);
        spawn(async move {
            while self.position.get_untracked() < self.length {
                sleep(Duration::from_millis(16)).await;
                self.position.update(|position| *position += 3);
            }
            Ok(())
        });
    }

    fn replay_button(self) -> impl IntoView {
        button("Replay")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Small)
            .disabled(move || self.is_running())
            .on_press(move || self.replay())
            .style(style().align_self(Align::Start))
    }
}

/// A block with a copy button that waits for the whole code.
fn streamed(code: Value<String>, stream: Stream) -> CodeBlock {
    code_block(code)
        .copy_button(false)
        .actions(copy_button(code).disabled(move || stream.is_running()))
}

fn streaming() -> impl IntoView {
    const INSTALL: &str = "pnpm dlx shadcn@latest add code-block";
    let install_at = samples::SOURCE.len();
    let search_at = install_at + INSTALL.len();
    let stream = Stream::new(search_at + samples::SEARCH_DIFF.len());
    let search = stream.arrived(samples::SEARCH_DIFF, search_at);
    let diff = memo(move || diff_lines(&search.get()));
    stack((
        streamed(stream.arrived(samples::SOURCE, 0), stream)
            .title("app/api/chat/route.ts")
            .highlight(script())
            .line_numbers(true)
            .highlight_lines(vec![6, 7, 8, 9]),
        show(
            move || stream.position.get() > install_at,
            move || {
                code_block(stream.arrived(INSTALL, install_at))
                    .copy_button(false)
                    .highlight(syntax_highlighter(highlight::shell))
            },
        ),
        show(
            move || stream.position.get() > search_at,
            move || {
                streamed(memo(move || diff.get().code), stream)
                    .title("components/search.tsx")
                    .highlight(script())
                    .line_numbers(true)
                    .added_lines(move || diff.get().added)
                    .removed_lines(move || diff.get().removed)
            },
        ),
        stream.replay_button(),
    ))
}
// end example

// example: markdown
fn markdown() -> impl IntoView {
    const INTRO: &str = "Wrap the input in a useDebounce hook:";
    const NEXT: &str = "Then install it:";
    const INSTALL: &str = "pnpm dlx shadcn@latest add use-debounce";
    let next_at = INTRO.len() + samples::USE_DEBOUNCE.len();
    let install_at = next_at + NEXT.len();
    let stream = Stream::new(install_at + INSTALL.len());
    let fence =
        |code: Value<String>, language: &'static str| streamed(code, stream).title(language);
    let intro = row((
        text("Wrap the input in a"),
        basic::inline_code("useDebounce").style(
            style()
                .font_size(12.6)
                .font_weight(400)
                .line_height(16.0 / 12.6)
                .padding_x(4)
                .padding_y(2),
        ),
        text("hook:"),
    ))
    .style(style().gap(4).align_items(Align::Center));
    column((
        intro,
        fence(stream.arrived(samples::USE_DEBOUNCE, INTRO.len()), "tsx").highlight(script()),
        text(stream.arrived(NEXT, next_at)),
        fence(stream.arrived(INSTALL, install_at), "bash")
            .highlight(syntax_highlighter(highlight::shell))
            .style(style().margin_bottom(12)),
        stream.replay_button(),
    ))
    .style(
        style()
            .width(pct(100))
            .gap(16)
            .font_size(14)
            .line_height(20.0 / 14.0),
    )
}
// end example

// example: languages
/// Text with terminal colors as plain text and the styles of its lines.
fn terminal_lines(output: &str) -> (String, Vec<Vec<StyledRange>>) {
    let mut plain = String::new();
    let mut lines = Vec::new();
    for line in output.split('\n') {
        let mut text = String::new();
        let mut ranges = Vec::new();
        for part in line.split("\u{1b}[") {
            let (code, rest) = part.split_once('m').unwrap_or(("", part));
            let (code, rest) = match code {
                "31" | "32" | "2" | "39" | "22" => (code, rest),
                _ => ("", part),
            };
            let look = match code {
                "31" => style().color(kivact::ui::theme::syntax::KEYWORD),
                "32" => style().color(kivact::ui::theme::syntax::TAG),
                "2" => style().color(kivact::ui::theme::syntax::PROPERTY.with_alpha(0.5)),
                _ => style().color(kivact::ui::theme::syntax::PROPERTY),
            };
            let start = text.len();
            text.push_str(rest);
            ranges.push(StyledRange {
                range: start..text.len(),
                style: look,
            });
        }
        if !lines.is_empty() {
            plain.push('\n');
        }
        plain.push_str(&text);
        lines.push(ranges);
    }
    (plain, lines)
}

fn languages() -> impl IntoView {
    let (output, lines) = terminal_lines(samples::TEST_OUTPUT);
    stack((
        code_block(samples::PACKAGE_JSON)
            .copy_button(false)
            .title("package.json")
            .highlight(syntax_highlighter(highlight::json)),
        code_block(samples::GLOBALS_CSS)
            .copy_button(false)
            .title("app/globals.css")
            .highlight(syntax_highlighter(highlight::css)),
        code_block(samples::MAIN_PY)
            .copy_button(false)
            .title("main.py")
            .highlight(syntax_highlighter(highlight::python)),
        code_block("An unknown language renders as plain lines.")
            .copy_button(false)
            .title("notes.txt"),
        code_block(output)
            .copy_button(false)
            .title("ANSI")
            .wrap(true)
            .highlight(highlighter(lines, |lines, _, index: &usize| {
                (lines.get(*index).cloned().unwrap_or_default(), index + 1)
            })),
    ))
}
// end example

// example: card-dialog
fn card_and_dialog() -> impl IntoView {
    let open = signal(false);
    stack((
        card(
            code_block("pnpm add ai @ai-sdk/react zod")
                .title("Terminal")
                .highlight(syntax_highlighter(highlight::shell)),
        )
        .header(
            basic::card_header("Install the AI SDK")
                .description("Add the packages to your project."),
        )
        .style(style().width(pct(100))),
        button("View route")
            .variant(ButtonVariant::Outline)
            .on_press(move || open.set(true))
            .style(style().align_self(Align::Start)),
        dialog("app/api/chat/route.ts", open)
            .description("The route that streams the answer.")
            .content(|| {
                code_block(samples::SOURCE)
                    .copy_button(false)
                    .highlight(script())
                    .line_numbers(true)
            }),
    ))
}
// end example

// example: message
fn chat_answer() -> impl IntoView {
    column((
        chat_message(chat_bubble("How do I stream a response?")).sender(ChatSender::User),
        chat_message(
            column((
                text("Create a route handler that returns the stream:"),
                code_block(samples::SOURCE)
                    .title("app/api/chat/route.ts")
                    .highlight(script()),
                text("The client reads it with useChat."),
            ))
            .style(style().width(pct(100)).gap(12)),
        ),
    ))
    .style(style().width(pct(100)).gap(16))
}
// end example

// example: tabs
fn file_tabs() -> impl IntoView {
    let options = vec![
        ListItem::new("route", "route.ts"),
        ListItem::new("chat", "chat.tsx"),
        ListItem::new("env", ".env.local"),
    ];
    tabs("Files", options, signal("route"))
        .content(|key| {
            let (title, code, colors) = match key {
                "route" => ("app/api/chat/route.ts", samples::SOURCE, script()),
                "chat" => ("components/chat.tsx", samples::CHAT, script()),
                _ => (
                    ".env.local",
                    "AI_GATEWAY_API_KEY=your-api-key",
                    syntax_highlighter(highlight::shell),
                ),
            };
            code_block(code)
                .title(title)
                .highlight(colors)
                .line_numbers(true)
        })
        .style(style().width(pct(100)))
}
// end example

// example: rtl
fn rtl() -> impl IntoView {
    provide_direction(ReadingDirection::Rtl, || {
        column((
            text("أنشئ ملف المسار وأعد البث إلى العميل."),
            code_block(samples::SOURCE)
                .title("app/api/chat/route.ts")
                .highlight(script())
                .line_numbers(true),
        ))
        .style(
            style()
                .width(pct(100))
                .gap(12)
                .font_size(14)
                .line_height(20.0 / 14.0),
        )
    })
}
// end example

// example: reactive
fn reactive() -> impl IntoView {
    let source = signal("fn main() {}".to_string());
    stack((
        text_area(source).label("Source"),
        code_block(source)
            .title("main.rs")
            .highlight(syntax_highlighter(rust_tokens)),
    ))
}
// end example
