//! Catalog page of Trace: statuses, details, nested steps and a scripted conversation.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::geometry::Edge;
use kivact::interaction::use_toaster;
use kivact::prelude::*;
use kivact::state::IntoText;
use kivact::style::Length;
use kivact::ui::{ChatSender, DialogKind, badge, chat_bubble, chat_message, code_block};
use kivact_ui_basic as basic;
use kivact_ui_basic::{ChatBubbleVariant, CodeBlockSize, CodeBlockVariant, TraceStatus};
use std::time::Duration;

pub(crate) fn page() -> Page {
    Page::new("trace", "Trace", "Components", include_str!("trace.rs"))
        .description("Displays reasoning, tool calls and other activity of an assistant as compact lines.")
        .usage("use kivact::prelude::*;\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "chat",
            "Chat",
            "A scripted conversation with an assistant that uses tools. Each step is a line; a command waits for approval.",
            chat,
        ).wide())
        .example(Example::new(
            "rows",
            "Rows",
            "A running line, a line with a detail, and lines that open something else with on_press.",
            rows,
        ))
        .example(Example::new(
            "tool-calls",
            "Tool Calls",
            "detail makes a line open and close; TraceStatus::Error shows a failure.",
            tool_calls,
        ))
        .example(Example::new(
            "reasoning",
            "Reasoning",
            "The thoughts of a finished answer, and an answer that streams its thoughts first.",
            reasoning,
        ))
        .example(Example::new(
            "chain-of-thought",
            "Chain of Thought",
            "A trace inside the detail of a line.",
            chain_of_thought,
        ))
        .example(Example::new(
            "task",
            "Task",
            "A task with its steps.",
            task,
        ))
        .example(Example::new(
            "sources",
            "Sources",
            "trailing marks the lines that open a page.",
            sources,
        ))
        .example(Example::new(
            "whole-turn",
            "Whole Turn",
            "Everything an assistant did for one answer.",
            whole_turn,
        ).wide())
        .example(Example::new(
            "status",
            "Status and description",
            "Kivact only: the four states, and the element's description after the title.",
            statuses,
        ))
}

const REASONING: &str = "The user wants to know why the checkout deploy is slow, so I should start from the build log instead of guessing.\n\nThe install and compile steps finish in under a minute. Image optimization takes almost four, and it runs on every deploy because the cache key includes the commit hash.\n\nKeying the cache on the lockfile and the image directory should let most deploys skip that step entirely.";

/// The output of a tool, in a small block.
fn output(code: impl IntoText) -> kivact::ui::CodeBlock {
    code_block(code)
        .variant(CodeBlockSize::Sm)
        .copy_button(false)
        .wrap(true)
        .max_height(256)
}

/// A line with an icon.
fn line(name: &'static str, title: impl IntoText) -> basic::TraceLine {
    basic::trace_line(title).icon(icon(name))
}

/// A line that opens the file it names.
fn file(title: &'static str) -> basic::TraceLine {
    line("file-text", title)
        .end(icon("chevron-right"))
        .on_press(move || {
            use_toaster().push(Toast::new(title));
        })
}

// example: chat
/// What happens in the scripted conversation.
#[derive(Clone, Copy)]
enum Step {
    /// The user sends a message.
    User(&'static str),
    Thought(&'static str),
    Tool(Tool),
    /// The user has to allow this command.
    Approval(&'static str),
    Answer(&'static str),
    Sources(&'static [&'static str]),
}

/// A tool call: its icon, its title while it runs and after, and its output.
#[derive(Clone, Copy)]
struct Tool {
    icon: &'static str,
    running: &'static str,
    done: &'static str,
    output: &'static str,
    failed: bool,
}

impl Step {
    /// The conversation waits here for the user.
    fn waits(self) -> bool {
        matches!(self, Self::User(_) | Self::Approval(_))
    }
}

const fn tool(
    icon: &'static str,
    running: &'static str,
    done: &'static str,
    output: &'static str,
) -> Step {
    Step::Tool(Tool {
        icon,
        running,
        done,
        output,
        failed: false,
    })
}

const SCRIPT: &[Step] = &[
    Step::User("What's the weather in Lisbon and Tokyo?"),
    Step::Thought(
        "The user wants the weather in two cities. I'll look both up at once, then compare them in a sentence.",
    ),
    tool(
        "sun",
        "Getting weather for Lisbon",
        "Got weather for Lisbon",
        "Lisbon, Portugal\n18°C, Mainly clear",
    ),
    tool(
        "sun",
        "Getting weather for Tokyo",
        "Got weather for Tokyo",
        "Tokyo, Japan\n26°C, Clear sky",
    ),
    Step::Answer("Lisbon is 18°C and mainly clear. Tokyo is warmer at 26°C under a clear sky."),
    Step::User("Search Wikipedia for the Voyager probes and summarise with sources."),
    Step::Thought(
        "Start with a Wikipedia search. The Voyager 1 article should say where the probe is now.",
    ),
    tool(
        "book-open",
        "Searching Wikipedia for “Voyager probes”",
        "Searched Wikipedia for “Voyager probes”",
        "Voyager program\nVoyager 1\nVoyager 2",
    ),
    tool(
        "globe",
        "Fetching en.wikipedia.org/wiki/Voyager_1",
        "Fetched en.wikipedia.org/wiki/Voyager_1",
        "HTTP 200 · Voyager 1 - Wikipedia\n\nVoyager 1 is a space probe launched by NASA on September 5, 1977. It is the most distant human-made object from Earth.",
    ),
    Step::Answer(
        "NASA launched both Voyager probes in 1977 to study the outer planets. Both have since reached interstellar space, and Voyager 1 is the most distant human-made object from Earth.",
    ),
    Step::Sources(&["Voyager program", "Voyager 1"]),
    Step::User("Read the README and the changelog, then check the Node version."),
    Step::Thought("Read both files first. Running a command needs the user's approval."),
    tool(
        "file-text",
        "Reading README.md",
        "Read README.md",
        "# Acme Chat\n\nA chat app built with Next.js and the AI SDK.",
    ),
    Step::Tool(Tool {
        icon: "file-text",
        running: "Reading CHANGELOG.md",
        done: "Couldn't read CHANGELOG.md",
        output: "ENOENT: no such file or directory, open 'CHANGELOG.md'",
        failed: true,
    }),
    Step::Approval("node --version"),
    Step::Answer("The README covers setup and the chat route. There is no changelog."),
];

/// How far the conversation is, and whether the command was allowed.
#[derive(Clone, Copy, Default, PartialEq)]
struct Progress {
    /// The steps before this one are done; this one runs or waits.
    step: usize,
    approved: bool,
}

/// Continue from a step that waited, up to the next one that does.
fn advance(progress: Signal<Progress>) {
    progress.update(|progress| progress.step += 1);
    spawn(async move {
        while SCRIPT
            .get(progress.get_untracked().step)
            .is_some_and(|step| !step.waits())
        {
            sleep(Duration::from_millis(900)).await;
            progress.update(|progress| progress.step += 1);
        }
        Ok(())
    });
}

fn chat() -> impl IntoView {
    let progress = signal(Progress::default());
    let started = memo(move || {
        let step = progress.get().step;
        // A message the user has not sent yet does not show.
        let waits_to_send = matches!(SCRIPT.get(step), Some(Step::User(_)) | None);
        if waits_to_send { step } else { step + 1 }
    });
    let current = move || SCRIPT.get(progress.get().step).copied();
    column((
        for_index(
            move || (0..started.get()).collect::<Vec<_>>(),
            move |index, _| step_view(index, progress),
        ),
        button(move || {
            if current().is_some() {
                "Send message"
            } else {
                "Reset"
            }
        })
        .variant(ButtonVariant::Outline)
        .size(ControlSize::Small)
        .disabled(move || !matches!(current(), Some(Step::User(_)) | None))
        .on_press(move || {
            if SCRIPT.get(progress.get_untracked().step).is_some() {
                advance(progress);
            } else {
                progress.set(Progress::default());
            }
        })
        .style(style().align_self(Align::Start).margin_top(Length::Auto)),
    ))
    .style(
        style()
            .width(pct(100))
            .max_width(576)
            .min_height(384)
            .gap(12)
            .font_size(14),
    )
}

fn step_view(index: usize, progress: Signal<Progress>) -> View {
    let running = memo(move || progress.get().step == index);
    match SCRIPT[index] {
        Step::User(message) => chat_message(chat_bubble(message).variant(ChatBubbleVariant::Muted))
            .sender(ChatSender::User)
            .into_view(),
        Step::Thought(thought) => line(
            "brain",
            move || if running.get() { "Thinking" } else { "Thought" },
        )
        .status(status(running))
        .detail(move || text(thought))
        .into_view(),
        Step::Tool(tool) => {
            let title = move || {
                if running.get() {
                    tool.running
                } else {
                    tool.done
                }
            };
            line(tool.icon, title)
                .status(move || match (running.get(), tool.failed) {
                    (true, _) => TraceStatus::Running,
                    (false, true) => TraceStatus::Error,
                    (false, false) => TraceStatus::Done,
                })
                .detail(move || {
                    let block = output(tool.output);
                    if tool.failed {
                        block.variant(CodeBlockVariant::Destructive)
                    } else {
                        block
                    }
                })
                .into_view()
        }
        Step::Approval(command) => dynamic(
            move || (running.get(), progress.get().approved),
            move |state| match state {
                (true, _) => approval(command, progress).into_view(),
                (false, true) => line("terminal", format!("Ran {command}"))
                    .detail(|| output("v24.18.0"))
                    .into_view(),
                (false, false) => line("terminal", format!("Denied {command}")).into_view(),
            },
        )
        .into_view(),
        Step::Answer(answer) => text(answer).style(style().line_height(1.625)).into_view(),
        Step::Sources(titles) => line("link", format!("Used {} sources", titles.len()))
            .detail(move || {
                basic::trace(titles.iter().map(|title| source(title)).collect::<Vec<_>>())
            })
            .into_view(),
    }
}

fn status(running: Value<bool>) -> Value<TraceStatus> {
    memo(move || {
        if running.get() {
            TraceStatus::Running
        } else {
            TraceStatus::Done
        }
    })
}

/// The question before a command runs.
fn approval(command: &'static str, progress: Signal<Progress>) -> impl IntoView {
    let answer = move |approved| {
        progress.update(|progress| progress.approved = approved);
        advance(progress);
    };
    kivact::ui::item_row(format!("Run {command}?"))
        .variant(basic::ItemVariant::Outline)
        .variant(basic::ItemSize::Sm)
        .description("The command runs in this project.")
        .media(icon("terminal"))
        .actions((
            button("Deny")
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Small)
                .on_press(move || answer(false)),
            button("Approve")
                .size(ControlSize::Small)
                .on_press(move || answer(true)),
        ))
}
// end example

// example: rows
fn rows() -> impl IntoView {
    // Which of the two overlays is open.
    let open = signal(None::<&'static str>);
    let shows = move |name: &'static str| {
        binding(
            move || open.get() == Some(name),
            move |shown| open.set(shown.then_some(name)),
        )
    };
    let list = |items: &'static [&'static str]| {
        column(items.iter().map(|item| text(*item)).collect::<Vec<_>>()).style(style().gap(8))
    };
    basic::trace((
        line("file-search", "Scanning 52 files").status(TraceStatus::Running),
        line("terminal", "Ran node --version").detail(|| output("v24.18.0")),
        file("Read apps/v4/lib/docs.ts"),
        line("file-search", "Explored 4 files")
            .end(icon("chevron-right"))
            .on_press(move || open.set(Some("files"))),
        line("globe", "Searched the web for cache keys")
            .end(icon("chevron-right"))
            .on_press(move || open.set(Some("search"))),
        dialog("Explored 4 files", shows("files"))
            .kind(DialogKind::Drawer(Edge::Right))
            .description("Files read while preparing the response.")
            .content(move || {
                list(&[
                    "apps/v4/lib/docs.ts",
                    "apps/v4/lib/components.ts",
                    "apps/v4/next.config.mjs",
                    "apps/v4/package.json",
                ])
                .style(style().font_family("Geist Mono").font_size(12))
            }),
        dialog("Searched the web for cache keys", shows("search"))
            .description("Three results were used in the response.")
            .content(move || {
                list(&[
                    "Caching build outputs",
                    "Image optimization reference",
                    "Deploy hooks and cache keys",
                ])
                .style(style().font_size(14))
            }),
    ))
}
// end example

// example: tool-calls
/// Web sites in a wrapping row.
fn sites(names: &'static [&'static str]) -> impl IntoView {
    let badges = names
        .iter()
        .map(|name| badge(*name).variant(basic::BadgeVariant::Secondary));
    row(badges.collect::<Vec<_>>()).style(style().flex_wrap(true).gap(6))
}

fn tool_calls() -> impl IntoView {
    basic::trace((
        line("terminal", "Running npm --version")
            .status(TraceStatus::Running)
            .detail(|| output("$ npm --version")),
        line(
            "globe",
            "Searched the web for app getting started installation",
        )
        .detail(|| {
            sites(&[
                "example.com/docs/install",
                "example.com/blog/getting-started",
            ])
        }),
        line("search", "Searched for minimumReleaseAge"),
        line("terminal", "Ran node --version")
            .open(signal(true))
            .detail(|| output("$ node --version\nv24.18.0")),
        line("terminal", "Failed to run pnpm --version")
            .status(TraceStatus::Error)
            .detail(|| output("command not found: pnpm").variant(CodeBlockVariant::Destructive)),
    ))
}
// end example

// example: reasoning
fn reasoning() -> impl IntoView {
    const QUESTION: &str = "Why is the checkout deploy so slow?";
    const ANSWER: &str = "Image optimization is the bottleneck. It reruns on every deploy because the cache key includes the commit hash. Key it on the lockfile and the image directory instead.";
    // The bytes that have arrived of the thoughts and then the answer, once asked.
    let arrived = signal(None::<usize>);
    let part = move |text: &'static str, from: usize| {
        memo(move || {
            let end = arrived.get().unwrap_or(0).saturating_sub(from);
            text[..end.min(text.len())].to_owned()
        })
    };
    let thinks = memo(move || arrived.get().is_some_and(|bytes| bytes < REASONING.len()));
    let length = REASONING.len() + ANSWER.len();
    let ask = move || {
        arrived.set(Some(0));
        spawn(async move {
            while arrived.get_untracked().is_some_and(|bytes| bytes < length) {
                sleep(Duration::from_millis(20)).await;
                arrived.update(|bytes| *bytes = bytes.map(|bytes| bytes + 4));
            }
            Ok(())
        });
    };
    let answer = move || {
        column((
            text(QUESTION).style(style().font_weight(500)),
            basic::trace_line(move || if thinks.get() { "Thinking" } else { "Thought" })
                .status(status(thinks))
                .detail(move || text(part(REASONING, 0))),
            text(part(ANSWER, REASONING.len())).style(style().line_height(1.625)),
        ))
        .style(style().gap(16).font_size(14))
    };
    let live = column((
        show(move || arrived.get().is_some(), answer),
        button(move || {
            if arrived.get().is_some() {
                "Reset"
            } else {
                "Send message"
            }
        })
        .variant(ButtonVariant::Outline)
        .size(ControlSize::Small)
        .disabled(move || arrived.get().is_some_and(|bytes| bytes < length))
        .on_press(move || {
            if arrived.get_untracked().is_some() {
                arrived.set(None);
            } else {
                ask();
            }
        })
        .style(style().align_self(Align::Start).margin_top(Length::Auto)),
    ))
    .style(
        style()
            .min_height(320)
            .gap(16)
            .padding_top(32)
            .border_top(1, basic::BORDER),
    );
    column((
        basic::trace_line("Thought for 12 seconds").detail(|| text(REASONING)),
        live,
    ))
    .style(style().width(pct(100)).gap(32))
}
// end example

// example: chain-of-thought
fn chain_of_thought() -> impl IntoView {
    basic::trace_line("Looking into the slow deploy")
        .status(TraceStatus::Running)
        .open(signal(true))
        .detail(|| {
            basic::trace((
                line("search", "Searched for the checkout build log")
                    .detail(|| sites(&["vercel.com", "github.com", "nextjs.org"])),
                line("file-text", "Read the last twelve deploys")
                    .open(signal(true))
                    .detail(|| text("Image optimization takes almost four minutes on every deploy. The other steps finish in under a minute.")),
                line("search", "Searching for the cache key")
                    .status(TraceStatus::Running)
                    .detail(|| output("cache key image optimization")),
            ))
        })
        .style(style().font_size(16))
}
// end example

// example: task
fn task() -> impl IntoView {
    basic::trace_line("Found the project files")
        .open(signal(true))
        .detail(|| {
            basic::trace((
                line("search", "Searched for app/page.tsx"),
                file("Read app/page.tsx"),
                line("file-search", "Scanned 52 files"),
                file("Read app/layout.tsx"),
            ))
        })
}
// end example

// example: sources
/// A line that opens a web page.
fn source(title: &'static str) -> basic::TraceLine {
    line("globe", title)
        .end(icon("arrow-up-right"))
        .on_press(move || {
            use_toaster().push(Toast::new(title));
        })
}

fn sources() -> impl IntoView {
    basic::trace_line("Used 3 sources")
        .open(signal(true))
        .detail(|| {
            basic::trace((
                source("Caching build outputs | example.com"),
                source("Image optimization reference | example.com"),
                source("Deploy hooks and cache keys | example.com"),
            ))
        })
}
// end example

// example: whole-turn
fn whole_turn() -> impl IntoView {
    let commands = || {
        basic::trace((
            line("terminal", "Ran node --version").detail(|| output("v24.18.0")),
            line("terminal", "Ran mkdir -p dist"),
            line("terminal", "Failed to run pnpm --version")
                .status(TraceStatus::Error)
                .detail(|| {
                    output("command not found: pnpm").variant(CodeBlockVariant::Destructive)
                }),
        ))
    };
    basic::trace_line("Worked for 2m 4s, 1 command failed")
        .status(TraceStatus::Error)
        .open(signal(true))
        .detail(move || {
            column((
                basic::trace((
                    line("brain", "Thought for 12 seconds").detail(|| text(REASONING)),
                    line("terminal", "Ran 3 commands, 1 failed")
                        .status(TraceStatus::Error)
                        .open(signal(true))
                        .detail(commands),
                )),
                text("Node is installed and pnpm is not. Reading the docs config."),
                file("Read apps/v4/lib/docs.ts"),
            ))
            .style(style().gap(8))
        })
        .style(style().max_width(448).font_size(16))
}
// end example

// example: status
fn statuses() -> impl IntoView {
    basic::trace((
        line("search", "Searched the web").description("1.2s"),
        line("file-text", "Reading 3 files").status(TraceStatus::Running),
        line("terminal", "Failed to run the tests").status(TraceStatus::Error),
        line("globe", "Publish the site").status(TraceStatus::Pending),
    ))
}
// end example
