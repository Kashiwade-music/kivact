//! Role: Tests of attachments, markers and traces: what is a button and what opens.

use kivact::prelude::*;
use kivact::test::{RenderOptions, Screen, render_with_handle};
use kivact_ui_basic as basic;

fn mount<H: 'static, V: IntoView>(view: impl FnOnce() -> (H, V) + 'static) -> (Screen, H) {
    render_with_handle(
        RenderOptions::with_theme(basic::theme(kivact::style::ThemeMode::Light))
            .window_size(480.0, 480.0)
            .reduced_motion(),
        view,
    )
}

#[test]
fn an_attachment_and_its_actions_are_separate_buttons() {
    let (screen, (opened, removed)) = mount(|| {
        let (opened, removed) = (signal(0), signal(0));
        (
            (opened, removed),
            basic::attachment("report.pdf")
                .description("PDF")
                .actions(button("Remove").on_press(move || removed.update(|n| *n += 1)))
                .on_press(move || opened.update(|n| *n += 1)),
        )
    });
    screen.get_by_role(Role::Button, "Remove").click();
    assert_eq!((opened.get_untracked(), removed.get_untracked()), (0, 1));
    screen
        .get_by_role(Role::Button, "report.pdf")
        .press_key(Key::Enter);
    assert_eq!((opened.get_untracked(), removed.get_untracked()), (1, 1));
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_marker_is_text_until_it_has_a_handler() {
    let (screen, presses) = mount(|| {
        let presses = signal(0);
        (
            presses,
            column((
                basic::marker("Today"),
                basic::marker("Load more").on_press(move || presses.update(|n| *n += 1)),
            )),
        )
    });
    screen.get_by_text("Today");
    assert!(screen.query_by_role(Role::Button, "Today").is_none());
    screen.get_by_role(Role::Button, "Load more").click();
    assert_eq!(presses.get_untracked(), 1);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_trace_line_with_a_detail_opens_and_the_binding_follows() {
    let (screen, open) = mount(|| {
        let open = signal(false);
        (
            open,
            basic::trace((
                basic::trace_line("Read the settings"),
                basic::trace_line("Ran the tests")
                    .open(open)
                    .detail(|| text("2 of 14 tests failed.")),
            )),
        )
    });
    assert!(screen.query_by_text("2 of 14 tests failed.").is_none());
    let line = screen.get_by_role(Role::Button, "Ran the tests");
    assert_eq!(line.is_expanded(), Some(false));
    line.click();
    screen.run_until_idle();
    assert!(open.get_untracked());
    screen.get_by_text("2 of 14 tests failed.");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn an_attachment_can_be_a_link() {
    let (screen, opened) = mount(|| {
        let opened = signal(0);
        let file = basic::attachment("report.pdf")
            .link(true)
            .on_press(move || opened.update(|n| *n += 1));
        (opened, file)
    });
    screen.get_by_role(Role::Link, "report.pdf").click();
    assert_eq!(opened.get_untracked(), 1);
    assert!(screen.query_by_role(Role::Button, "report.pdf").is_none());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn messages_of_a_group_stand_6_px_apart_and_bubbles_8_px() {
    let (screen, ()) = mount(|| {
        let mark = |id: &'static str| node().test_id(id).style(style().height(20));
        let groups = column((
            basic::message_group((mark("first"), mark("second"))),
            basic::bubble_group((mark("third"), mark("fourth"))),
        ));
        ((), groups)
    });
    let top = |id: &str| screen.get_by_test_id(id).rect().expect("laid out").y;
    assert_eq!(top("second") - top("first"), 26.0);
    assert_eq!(top("fourth") - top("third"), 28.0);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_shimmer_moves_while_it_is_active_and_rests_otherwise() {
    let (screen, active) = render_with_handle(
        RenderOptions::with_theme(basic::theme(kivact::style::ThemeMode::Light)),
        || {
            let active = signal(true);
            (active, basic::shimmer("Reading 4 files").active(active))
        },
    );
    let frames = |screen: &Screen| {
        let before = screen.frame_ticks();
        screen.advance(std::time::Duration::from_millis(500));
        screen.frame_ticks() - before
    };
    assert!(frames(&screen) > 5);
    active.set(false);
    screen.run_until_idle();
    assert!(frames(&screen) <= 1, "an inactive one asks for no frame");
    active.set(true);
    screen.run_until_idle();
    assert!(frames(&screen) > 5, "it starts again");
    screen.set_reduced_motion(true);
    screen.run_until_idle();
    assert!(frames(&screen) <= 1, "and holds with reduced motion");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
