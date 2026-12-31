//! Role: Verify the public accordion, hover preview, drawer, and clipboard contracts.
use kivact::geometry::Edge;
use kivact::interaction::use_copy_feedback;
use kivact::prelude::*;
use kivact_public_api_tests::support::mount;
use std::time::Duration;

#[test]
fn disclosure_group_single_keeps_one_item_open() {
    let (screen, selected) = mount(|| {
        let selected = signal(Some("a"));
        (
            selected,
            kivact::ui::disclosure_group(
                [
                    kivact::ui::DisclosureItem::new("a", "Alpha", || text("Alpha content")),
                    kivact::ui::DisclosureItem::new("b", "Beta", || text("Beta content")),
                ],
                selected,
            ),
        )
    });
    screen.get_by_role(Role::Button, "Beta").click();
    assert_eq!(selected.get_untracked(), Some("b"));
    assert_eq!(
        screen.get_by_role(Role::Button, "Alpha").is_expanded(),
        Some(false)
    );
    assert_eq!(
        screen.get_by_role(Role::Button, "Beta").is_expanded(),
        Some(true)
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn hover_card_opens_after_the_delay_and_on_focus() {
    let (screen, ()) = mount(|| {
        (
            (),
            kivact::ui::hover_card(|| text("Preview body"))
                .label("Preview")
                .open_delay(Duration::from_millis(200))
                .close_delay(Duration::from_millis(50))
                .attach(button("Preview trigger")),
        )
    });
    screen.get_by_role(Role::Button, "Preview trigger").hover();
    screen.advance(Duration::from_millis(100));
    assert!(screen.query_by_role(Role::Dialog, "Preview").is_none());
    screen.advance(Duration::from_millis(150));
    assert!(screen.query_by_role(Role::Dialog, "Preview").is_some());
    screen.mouse_leave();
    screen.advance(Duration::from_millis(100));
    screen.get_by_role(Role::Button, "Preview trigger").focus();
    assert!(screen.query_by_role(Role::Dialog, "Preview").is_some());
    screen.press_key(Key::Escape);
    assert!(screen.query_by_role(Role::Dialog, "Preview").is_none());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn drawer_closes_on_swipe() {
    let (screen, open) = mount(|| {
        let open = signal(true);
        (
            open,
            dialog("Drawer", open)
                .kind(kivact::ui::DialogKind::Drawer(Edge::Bottom))
                .drag_handle(true)
                .content(|| text("Drawer body")),
        )
    });
    let handle = screen
        .get_by_role(Role::Group, "Drag to close")
        .rect()
        .expect("laid out")
        .center();
    screen.mouse_move(handle.x, handle.y);
    screen.mouse_down(MouseButton::Primary);
    screen.advance(Duration::from_millis(50));
    screen.mouse_move(handle.x, handle.y + 250.0);
    screen.mouse_up(MouseButton::Primary);
    assert!(!open.get_untracked());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn copy_feedback_resets_after_its_duration() {
    let (screen, copied) = mount(|| {
        let copy = use_copy_feedback(Duration::from_millis(200));
        (
            copy.is_copied(),
            button("Copy").on_press(move || copy.copy("Hello")),
        )
    });
    screen.get_by_role(Role::Button, "Copy").click();
    assert!(copied.get_untracked());
    screen.advance(Duration::from_millis(150));
    screen.get_by_role(Role::Button, "Copy").click();
    screen.advance(Duration::from_millis(100));
    assert!(
        copied.get_untracked(),
        "a repeated copy restarts the confirmation duration"
    );
    screen.advance(Duration::from_millis(150));
    assert!(!copied.get_untracked());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn hover_card_controlled_binding_rejection_and_external_close_are_authoritative() {
    let (screen, open) = mount(|| {
        let open = signal(false);
        (
            open,
            column((
                kivact::ui::hover_card(|| text("Readonly body"))
                    .label("Readonly")
                    .open(binding(|| false, |_| ()))
                    .open_delay(Duration::ZERO)
                    .attach(button("Readonly trigger")),
                kivact::ui::hover_card(|| text("Controlled body"))
                    .label("Controlled")
                    .open(open)
                    .open_delay(Duration::ZERO)
                    .attach(button("Controlled trigger")),
            )),
        )
    });
    screen.get_by_role(Role::Button, "Readonly trigger").hover();
    assert!(screen.query_by_role(Role::Dialog, "Readonly").is_none());
    screen
        .get_by_role(Role::Button, "Controlled trigger")
        .hover();
    assert!(open.get_untracked());
    open.set(false);
    screen.advance(Duration::ZERO);
    assert!(screen.query_by_role(Role::Dialog, "Controlled").is_none());
    screen.advance(Duration::from_millis(1000));
    assert!(
        !open.get_untracked(),
        "the same pointer engagement cannot reopen an external close"
    );
    screen.mouse_leave();
    screen
        .get_by_role(Role::Button, "Controlled trigger")
        .hover();
    assert!(open.get_untracked());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn focus_during_the_open_delay_opens_the_hover_card_at_once() {
    let (screen, ()) = mount(|| {
        (
            (),
            kivact::ui::hover_card(|| text("Preview body"))
                .label("Preview")
                .open_delay(Duration::from_millis(200))
                .attach(button("Preview trigger")),
        )
    });
    let trigger = screen.get_by_role(Role::Button, "Preview trigger");
    trigger.hover();
    screen.advance(Duration::from_millis(50));
    assert!(
        screen.query_by_role(Role::Dialog, "Preview").is_none(),
        "the open delay runs"
    );
    trigger.focus();
    assert!(
        screen.query_by_role(Role::Dialog, "Preview").is_some(),
        "focus ends the delay"
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn the_title_content_of_a_section_is_drawn_and_the_title_names_it() {
    let (screen, open) = mount(|| {
        let open = signal(false);
        let section = kivact::ui::disclosure("Alpha", open, || text("Alpha content"))
            .title_content(row((icon("clock"), text("Drawn title"))));
        let group = kivact::ui::disclosure_group(
            [
                kivact::ui::DisclosureItem::new("b", "Beta", || text("Beta content"))
                    .title_content(text("Drawn item")),
            ],
            signal(None::<&str>),
        );
        (open, column((section, group)))
    });
    for shown in ["Drawn title", "Drawn item"] {
        assert!(screen.query_by_text(shown).is_some(), "{shown}");
    }
    assert!(screen.query_by_role(Role::Button, "Beta").is_some());
    screen.get_by_role(Role::Button, "Alpha").click();
    assert!(open.get_untracked());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_copy_button_copies_confirms_and_can_be_disabled() {
    let (screen, (disabled, copies)) = mount(|| {
        let (disabled, copies) = (signal(true), signal(0));
        let button = kivact::ui::copy_button("key-1")
            .disabled(disabled)
            .on_copy(move || copies.update(|count| *count += 1));
        ((disabled, copies), button)
    });
    let copy = || screen.get_by_role(Role::Button, "Copy");
    assert!(copy().is_disabled());
    let at = copy().rect().expect("laid out").center();
    screen.click_at(at.x, at.y);
    assert_eq!((screen.clipboard(), copies.get_untracked()), (None, 0));
    disabled.set(false);
    screen.run_until_idle();
    copy().click();
    assert_eq!(screen.clipboard().as_deref(), Some("key-1"));
    assert_eq!(copies.get_untracked(), 1);
    assert!(screen.query_by_role(Role::Button, "Copied").is_some());
    screen.advance(Duration::from_secs(3));
    copy();
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_section_that_is_open_from_the_start_does_not_unfold() {
    let (screen, open) = mount(|| {
        let open = signal(true);
        let content = || node().style(style().height(100).flex_shrink(0));
        let section = kivact::ui::disclosure("Details", open, content).animated(true);
        (open, section.test_id("section"))
    });
    let height = || {
        let section = screen.get_by_test_id("section").rect();
        section.expect("laid out").height
    };
    let whole = height();
    assert!(whole > 100.0, "{whole}");
    screen.advance(Duration::from_millis(50));
    assert_eq!(height(), whole);
    open.set(false);
    screen.advance(Duration::from_secs(1));
    let folded = height();
    open.set(true);
    screen.advance(Duration::from_millis(50));
    assert!(folded < height() && height() < whole, "{}", height());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
