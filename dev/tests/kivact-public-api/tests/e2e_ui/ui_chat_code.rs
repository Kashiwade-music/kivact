//! Role: Verify shared chat scrolling, native composition and selectable code contracts.
use kivact::interaction::{ChatThreadApi, use_chat_thread};
use kivact::prelude::*;
use kivact::ui::{
    ChatMessageStatus, ChatSender, chat_bubble, chat_composer, chat_message, chat_thread,
    chat_thread_item, code_block, use_chat_thread_context,
};
use kivact::view::Modifiers;
use kivact_public_api_tests::support::mount;
use std::time::Duration;
#[test]
fn chat_thread_is_a_log_and_follows_the_end() {
    let (screen, (items, _revision, offset)) = mount(|| {
        let items = signal((0..20).collect::<Vec<i32>>());
        let revision = signal(1_u64);
        let thread = use_chat_thread();
        let offset = thread.viewport_ref().scroll_offset();
        let messages = for_each(
            items,
            |id| *id,
            |id| {
                text(move || format!("Message {}", id.get()))
                    .style(style().height(24).flex_shrink(0))
            },
        );
        (
            (items, revision, offset),
            column((
                chat_thread(messages)
                    .name("Conversation")
                    .api(thread)
                    .history_revision(revision)
                    .gap(0.0)
                    .style(style().size(340, 144).flex_shrink(0)),
                kivact::ui::button("Load history").on_press(move || {
                    items.update(|v| {
                        v.splice(..0, [-2, -1]);
                    });
                    revision.set(2);
                }),
            )),
        )
    });
    screen.get_by_role(Role::Log, "Conversation");
    let initial = offset.get_untracked().y;
    assert!(initial > 100.0);
    items.update(|v| v.push(20));
    screen.advance(Duration::ZERO);
    assert!(offset.get_untracked().y > initial);
    screen
        .get_by_role(Role::Log, "Conversation")
        .scroll(0.0, -180.0);
    let detached = offset.get_untracked().y;
    items.update(|v| v.push(21));
    screen.advance(Duration::ZERO);
    assert!((offset.get_untracked().y - detached).abs() < 1.0);
    let anchor = screen.get_by_text("Message 9");
    let before = anchor.rect().expect("message laid out").y;
    screen.get_by_role(Role::Button, "Load history").click();
    assert!((anchor.rect().expect("message laid out").y - before).abs() < 1.0);
    screen.get_by_role(Role::Button, "Jump to latest").click();
    let latest = offset.get_untracked().y;
    assert!(latest > detached);
    items.update(|v| v.push(22));
    screen.advance(Duration::ZERO);
    assert!(offset.get_untracked().y > latest);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

/// What a test of the thread's handle holds on to.
#[derive(Clone, Copy)]
struct Log {
    thread: ChatThreadApi,
    items: Signal<Vec<i32>>,
    view: Value<Option<Rect>>,
    visible: Value<Vec<String>>,
}

impl Log {
    /// A thread six messages high. Every tenth message begins a turn.
    fn new(messages: i32) -> Self {
        let thread = use_chat_thread();
        Self {
            thread,
            items: signal((0..messages).collect()),
            view: thread.viewport_ref().rect(),
            visible: thread.visible_items(),
        }
    }

    fn view(self) -> impl IntoView {
        let messages = for_each(
            self.items,
            |id| *id,
            |id| {
                let id = id.get_untracked();
                chat_thread_item(
                    format!("message-{id}"),
                    text(format!("Message {id}")).style(style().height(24).flex_shrink(0)),
                )
                .scroll_anchor(id % 10 == 0)
            },
        );
        chat_thread(messages)
            .api(self.thread)
            .start_button(true)
            .gap(0.0)
            .style(style().size(340, 144).flex_shrink(0))
    }

    /// How far the message `id` is below the start of the view.
    fn place(self, screen: &kivact::test::Screen, id: i32) -> f64 {
        let message = screen.get_by_text(&format!("Message {id}"));
        let message = message.rect().expect("message laid out");
        message.y - self.view.get_untracked().expect("viewport laid out").y
    }
}

#[test]
fn a_chat_handle_scrolls_to_the_start_to_an_item_and_to_the_end() {
    let (screen, log) = mount(|| {
        let log = Log::new(20);
        (log, log.view())
    });
    screen.set_reduced_motion(true);
    // The rects are measured from their first reading on.
    let _ = log.visible.get_untracked();
    screen.advance(Duration::ZERO);
    assert_eq!(
        log.visible.get_untracked().last().map(String::as_str),
        Some("message-19")
    );
    assert!(log.thread.scroll_to_item("message-5"));
    screen.advance(Duration::ZERO);
    assert!(log.place(&screen, 5).abs() < 1.0);
    let visible: Vec<_> = (5..11).map(|id| format!("message-{id}")).collect();
    assert_eq!(log.visible.get_untracked(), visible);
    log.thread.scroll_to_start();
    screen.advance(Duration::ZERO);
    assert!(log.place(&screen, 0).abs() < 1.0);
    log.thread.scroll_to_end();
    screen.advance(Duration::ZERO);
    assert!((log.place(&screen, 19) - 120.0).abs() < 1.0);
    assert!(!log.thread.scroll_to_item("no such message"));
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn the_scroll_buttons_of_a_chat_show_only_where_there_is_more_to_read() {
    let (screen, log) = mount(|| {
        let log = Log::new(20);
        (log, log.view())
    });
    screen.set_reduced_motion(true);
    assert!(
        screen
            .query_by_role(Role::Button, "Jump to latest")
            .is_none()
    );
    screen.get_by_role(Role::Button, "Jump to start").click();
    screen.advance(Duration::from_secs(1));
    assert!(log.place(&screen, 0).abs() < 1.0);
    assert!(
        screen
            .query_by_role(Role::Button, "Jump to start")
            .is_none()
    );
    screen.get_by_role(Role::Button, "Jump to latest").click();
    screen.advance(Duration::from_secs(1));
    assert!((log.place(&screen, 19) - 120.0).abs() < 1.0);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_new_turn_goes_to_the_start_of_the_view_and_its_answer_grows_below() {
    let (screen, log) = mount(|| {
        let log = Log::new(20);
        (log, log.view())
    });
    screen.set_reduced_motion(true);
    log.items.update(|items| items.push(20));
    screen.advance(Duration::from_secs(1));
    assert!(log.place(&screen, 20).abs() < 1.0);
    // The answer fills the room below the question: nothing moves, and there
    // is nothing further down to go to.
    log.items.update(|items| items.extend(21..26));
    screen.advance(Duration::from_secs(1));
    assert!(log.place(&screen, 20).abs() < 1.0);
    let latest = || screen.query_by_role(Role::Button, "Jump to latest");
    assert!(latest().is_none());
    // A longer answer stays where the reader is, and the button leads on.
    log.items.update(|items| items.extend(26..30));
    screen.advance(Duration::from_secs(1));
    assert!(log.place(&screen, 20).abs() < 1.0);
    assert!(latest().is_some());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

/// A button that finds the thread it stands in.
#[component]
fn back_to_start() -> impl Element {
    let thread = use_chat_thread_context();
    button("Read from the start").on_press(move || {
        if let Some(thread) = thread {
            thread.scroll_to_start();
        }
    })
}

#[test]
fn a_part_inside_a_chat_moves_it_through_the_handle_of_its_context() {
    let (screen, view) = mount(|| {
        let thread = use_chat_thread();
        let rows: Vec<_> = (0..20)
            .map(|id| text(format!("Message {id}")).style(style().height(24).flex_shrink(0)))
            .collect();
        let log = chat_thread(rows)
            .api(thread)
            .composer(back_to_start())
            .style(style().size(340, 200).flex_shrink(0));
        (thread.viewport_ref().scroll_offset(), log)
    });
    screen.set_reduced_motion(true);
    assert!(view.get_untracked().y > 100.0);
    screen
        .get_by_role(Role::Button, "Read from the start")
        .click();
    screen.advance(Duration::ZERO);
    assert!(view.get_untracked().y.abs() < 1.0);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
#[test]
fn code_block_copies_and_numbers_lines() {
    let (screen, (source, numbered, expanded)) = mount(|| {
        let source = signal("fn main() {\n    println!(\"hello\");\n}".to_owned());
        let numbered = signal(true);
        let expanded = signal(true);
        (
            (source, numbered, expanded),
            code_block(source)
                .title("main.rs")
                .language("Rust")
                .line_numbers(numbered)
                .highlight(kivact::ui::highlighter((), |_, line, state: &bool| {
                    (
                        vec![kivact::style::StyledRange {
                            range: 0..line.len(),
                            style: kivact::style::style().color(kivact::style::color::ACCENT),
                        }],
                        !*state,
                    )
                }))
                .highlight_lines(vec![2])
                .added_lines(vec![3])
                .wrap(true)
                .collapsible(true)
                .collapsible_threshold(2usize)
                .open(expanded)
                .max_height(160)
                .footer(text("Example"))
                .style(style().width(360)),
        )
    });
    screen.get_by_text("1\n2\n3");
    let editor = screen.get_by_role(Role::TextBox, "main.rs");
    assert_eq!(editor.value(), Some(source.get_untracked()));
    editor.type_text("changed");
    assert_eq!(editor.value(), Some(source.get_untracked()));
    screen.get_by_role(Role::Button, "Copy").click();
    assert_eq!(screen.clipboard(), Some(source.get_untracked()));
    screen.get_by_role(Role::Button, "Copied");
    screen.advance(Duration::from_millis(2100));
    screen.get_by_role(Role::Button, "Copy");
    source.set("alpha\nbeta".into());
    screen.advance(Duration::ZERO);
    screen.get_by_text("1\n2");
    screen.get_by_role(Role::Button, "Copy").click();
    assert_eq!(screen.clipboard().as_deref(), Some("alpha\nbeta"));
    numbered.set(false);
    screen.advance(Duration::ZERO);
    assert!(screen.query_by_text("1\n2").is_none());
    expanded.set(false);
    screen.advance(Duration::ZERO);
    assert!(screen.query_by_role(Role::TextBox, "main.rs").is_none());
    screen
        .get_by_role(Role::Button, "main.rs")
        .press_key(Key::Space);
    assert!(expanded.get_untracked());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
#[test]
fn chat_composer_preserves_newlines_history_stop_and_ime() {
    let (screen, (draft, sent, stopped, stops)) = mount(|| {
        let draft = signal(String::new());
        let sent = signal(Vec::<String>::new());
        let stopped = signal(false);
        let stops = signal(0);
        (
            (draft, sent, stopped, stops),
            column((
                chat_message(chat_bubble("Hello"))
                    .author("Ada")
                    .sender(ChatSender::Assistant)
                    .time("10:42")
                    .status(ChatMessageStatus::Read),
                chat_composer(draft)
                    .on_submit(move |s| sent.update(|v| v.push(s)))
                    .stop_shown(stopped)
                    .on_stop(move || stops.update(|n| *n += 1))
                    .header_context(text("Context"))
                    .drawer(text("Attachments")),
            )),
        )
    });
    screen.get_by_text("Ada");
    screen.get_by_text("Read");
    let input = screen.get_by_role(Role::TextBox, "Message input");
    input.type_text("First");
    input.press_key_with(
        Key::Enter,
        Modifiers {
            shift: true,
            ..Modifiers::default()
        },
    );
    input.type_text("Second");
    assert!(sent.get_untracked().is_empty());
    input.press_key(Key::Enter);
    assert_eq!(sent.get_untracked(), vec!["First\nSecond"]);
    assert!(draft.get_untracked().is_empty());
    input.press_key(Key::ArrowUp);
    assert_eq!(input.value().as_deref(), Some("First\nSecond"));
    input.press_key(Key::ArrowDown);
    assert_eq!(input.value().as_deref(), Some(""));
    input.compose("draft");
    input.press_key(Key::Enter);
    assert_eq!(sent.get_untracked().len(), 1);
    input.commit("draft");
    input.press_key(Key::Enter);
    assert_eq!(sent.get_untracked().len(), 2);
    stopped.set(true);
    screen.advance(Duration::ZERO);
    input.type_text("waiting");
    input.press_key(Key::Enter);
    assert_eq!(sent.get_untracked().len(), 2);
    screen.get_by_role(Role::Button, "Stop").click();
    assert_eq!(stops.get_untracked(), 1);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn code_block_numbers_follow_native_wrapped_rows_and_recipe_line_height() {
    use kivact::style::LineHeight;
    use kivact::test::RenderOptions;
    let (screen, (source, width)) =
        kivact_public_api_tests::support::mount_with(
            RenderOptions::from_env().theme(Theme::light().with(
                kivact::ui::theme::CodeBlockTheme::default().code(|_theme, _state, base| {
                    base.font_size(18).line_height(LineHeight::px(31))
                }),
            )),
            || {
                let source = signal(format!("{}\ntail", "abcdefghij ".repeat(8)));
                let width = signal(220.0);
                (
                    (source, width),
                    code_block(source)
                        .title("Wrapped")
                        .line_numbers(true)
                        .wrap(true)
                        .test_id("wrapped-code")
                        .style(move || style().width(width.get())),
                )
            },
        );
    let numbers = gutter(screen.get_by_test_id("wrapped-code"));
    let text = numbers.text();
    let second = text
        .split('\n')
        .position(|line| line == "2")
        .expect("second source line is numbered");
    assert!(
        second > 1,
        "wrapped source leaves blank numbered rows: {text:?}"
    );
    let editor = screen.get_by_role(Role::TextBox, "Wrapped");
    editor.press_key_with(
        Key::End,
        Modifiers {
            ctrl: true,
            ..Modifiers::default()
        },
    );
    let caret = editor.text_caret().expect("native caret");
    let rect = numbers.rect().expect("gutter geometry");
    let rows = text.split('\n').count();
    let height = rect.height / rows as f64;
    assert!(
        (caret.y - rect.y - second as f64 * height).abs() < 2.0,
        "caret {caret:?}, gutter {rect:?}, rows {text:?}"
    );
    source.set(format!("tail\n{}", "abcdefghij ".repeat(8)));
    screen.advance(Duration::ZERO);
    assert_eq!(
        gutter(screen.get_by_test_id("wrapped-code"))
            .text()
            .split('\n')
            .position(|line| line == "2"),
        Some(1)
    );
    width.set(760.0);
    screen.advance(Duration::ZERO);
    let wide = gutter(screen.get_by_test_id("wrapped-code")).text();
    assert!(wide.split('\n').count() < rows);
    assert_eq!(editor.value(), Some(source.get_untracked()));
    screen.get_by_role(Role::Button, "Copy").click();
    assert_eq!(screen.clipboard(), Some(source.get_untracked()));
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

fn gutter(root: kivact::test::Locator<'_>) -> kivact::test::Locator<'_> {
    let mut pending = vec![root];
    while let Some(element) = pending.pop() {
        if element.text().starts_with("1\n") {
            return element;
        }
        pending.extend(element.children());
    }
    panic!("numbered gutter is mounted");
}

#[test]
fn a_bubble_with_a_handler_is_a_button_on_the_side_of_its_message() {
    let (screen, presses) = mount(|| {
        let presses = signal(0);
        (
            presses,
            column((
                chat_message(chat_bubble("Shall we start?")),
                chat_message(chat_bubble("Yes").on_press(move || presses.update(|n| *n += 1)))
                    .sender(ChatSender::User),
            ))
            .style(style().width(400)),
        )
    });
    let answer = screen.get_by_role(Role::Button, "Yes");
    answer.click();
    answer.press_key(Key::Enter);
    assert_eq!(presses.get_untracked(), 2);
    let left = |text: &str| screen.get_by_text(text).rect().expect("laid out").x;
    assert!(left("Yes") > left("Shall we start?") + 100.0);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_collapsed_code_block_keeps_its_first_lines_above_show_more() {
    let (screen, ()) = mount(|| {
        let code = (1..=20).map(|n| format!("line {n}")).collect::<Vec<_>>();
        (
            (),
            code_block(code.join("\n"))
                .title("long.txt")
                .collapsible(true)
                .collapsible_threshold(10usize)
                .collapsed_height(120)
                .open(signal(false))
                .test_id("block")
                .style(style().width(360)),
        )
    });
    let height = || {
        screen
            .get_by_test_id("block")
            .rect()
            .expect("laid out")
            .height
    };
    let folded = height();
    screen.assert_layout();
    // The code stays readable while folded.
    screen.get_by_role(Role::TextBox, "long.txt");
    screen.get_by_role(Role::Button, "Show more").click();
    screen.advance(Duration::from_secs(1));
    assert!(height() > folded + 100.0, "{folded} -> {}", height());
    screen.get_by_role(Role::Button, "Show less").click();
    screen.advance(Duration::from_secs(1));
    assert_eq!(height(), folded);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_code_block_unfolds_with_the_transition_of_the_disclosures_of_the_theme() {
    use kivact::ui::theme::{DisclosureMotion, DisclosureTheme};
    let motion = DisclosureMotion {
        duration: Duration::from_secs(10),
        ..DisclosureMotion::default()
    };
    let theme = Theme::light().with(DisclosureTheme::default().motion(motion));
    let options = kivact::test::RenderOptions::default().theme(theme);
    let screen = kivact::test::render_with(options, || {
        let code = (1..=20).map(|n| format!("line {n}")).collect::<Vec<_>>();
        code_block(code.join("\n"))
            .title("long.txt")
            .collapsible(true)
            .open(signal(false))
            .test_id("block")
            .style(style().width(360))
    });
    let height = || {
        let block = screen.get_by_test_id("block").rect();
        block.expect("laid out").height
    };
    let folded = height();
    screen.get_by_role(Role::Button, "long.txt").click();
    screen.advance(Duration::from_secs(1));
    let early = height();
    screen.advance(Duration::from_secs(11));
    let whole = height();
    assert!(
        folded < early && early < whole - 50.0,
        "{folded}, {early}, {whole}"
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
