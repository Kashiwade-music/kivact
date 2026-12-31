//! Role: Verify what each kind of dialog offers: closing, swiping, stacking, size.
use kivact::ErrorKind;
use kivact::custom::part;
use kivact::geometry::Edge;
use kivact::prelude::*;
use kivact::ui::{DialogKind, dialog_close};
use kivact::view::{PointerKind, PopupKind};
use kivact_public_api_tests::support::mount;
use std::time::Duration;

const CLOSE: &str = "Close";

#[test]
fn only_a_modal_and_a_sheet_have_a_close_button_of_their_own() {
    for (kind, has_close) in [
        (DialogKind::Modal, true),
        (DialogKind::Sheet(Edge::Right), true),
        (DialogKind::AlertModal, false),
        (DialogKind::Drawer(Edge::Bottom), false),
        (DialogKind::Popover, false),
    ] {
        let (screen, ()) = mount(move || {
            let shown = dialog("Panel", signal(false))
                .kind(kind)
                .content(|| text("Body"))
                .attach(button("Open"));
            ((), shown)
        });
        screen.get_by_role(Role::Button, "Open").click();
        screen.advance(Duration::from_secs(1));
        assert!(screen.query_by_text("Body").is_some(), "{kind:?}");
        let close = screen.query_by_role(Role::Button, CLOSE).is_some();
        assert_eq!(close, has_close, "{kind:?}");
        assert!(screen.errors().is_empty(), "{:?}", screen.errors());
    }
}

/// A drawer whose footer opens the next one, `levels` deep.
fn stacked(level: usize, levels: usize) -> View {
    let next = (level < levels).then(|| level + 1);
    dialog(format!("Drawer {level}"), signal(false))
        .kind(DialogKind::Drawer(Edge::Bottom))
        .content(move || text(format!("Body {level}")).style(style().height(120)))
        .footer(move || next.map(|next| stacked(next, levels)))
        .attach(button(format!("Open {level}")))
        .into_view()
}

#[test]
fn three_nested_drawers_settle_and_close_one_at_a_time() {
    let (screen, ()) = mount(|| ((), stacked(1, 3)));
    for level in 1..=3 {
        screen
            .get_by_role(Role::Button, &format!("Open {level}"))
            .click();
        screen.advance(Duration::from_secs(1));
        assert!(screen.query_by_text(&format!("Body {level}")).is_some());
    }
    for level in (1..=3).rev() {
        screen.press_key(Key::Escape);
        screen.advance(Duration::from_secs(1));
        assert!(
            screen.query_by_text(&format!("Body {level}")).is_none(),
            "{level}"
        );
        for below in 1..level {
            assert!(
                screen.query_by_text(&format!("Body {below}")).is_some(),
                "{below}"
            );
        }
    }
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn the_style_of_a_dialog_goes_to_its_panel() {
    let (screen, ()) = mount(|| {
        let shown = dialog("Wide", signal(true))
            .content(|| text("Body"))
            .test_id("panel")
            .style(style().width(420).max_width(420));
        ((), shown)
    });
    screen.advance(Duration::from_secs(1));
    let width = screen
        .get_by_test_id("panel")
        .rect()
        .expect("laid out")
        .width;
    assert!((width - 420.0).abs() < 1.0, "{width}");
}

#[test]
fn a_popover_leaves_the_page_in_use() {
    let (screen, presses) = mount(|| {
        let presses = signal(0);
        let page = row((
            dialog("Dimensions", signal(false))
                .kind(DialogKind::Popover)
                .content(|| text("Body"))
                .attach(button("Open")),
            button("Other").on_press(move || presses.update(|count| *count += 1)),
        ));
        (presses, page)
    });
    screen.get_by_role(Role::Button, "Open").click();
    screen.advance(Duration::from_secs(1));
    screen.get_by_role(Role::Button, "Other").click();
    screen.advance(Duration::from_secs(1));
    assert_eq!(presses.get_untracked(), 1);
    assert!(screen.query_by_text("Body").is_none());
}

#[test]
fn a_dialog_and_a_popover_trigger_say_that_they_open_a_dialog() {
    for kind in [DialogKind::Modal, DialogKind::Popover] {
        let (screen, ()) = mount(move || {
            let shown = dialog("Panel", signal(false))
                .kind(kind)
                .content(|| text("Body"))
                .attach(button("Open"));
            ((), shown)
        });
        let trigger = screen.get_by_role(Role::Button, "Open");
        assert_eq!(trigger.popup_kind(), Some(PopupKind::Dialog), "{kind:?}");
    }
}

#[test]
fn a_part_on_a_dialog_is_reported_once_and_the_dialog_still_opens() {
    let (screen, open) = mount(|| {
        let open = signal(false);
        let shown = dialog("Panel", open)
            .content(|| text("Body"))
            .test_id("panel")
            .with_node(|node| node.part(part(|input| input)));
        (open, shown)
    });
    for _ in 0..2 {
        open.set(true);
        screen.advance(Duration::from_secs(1));
        assert!(screen.query_by_text("Body").is_some());
        assert!(screen.query_by_test_id("panel").is_some());
        open.set(false);
        screen.advance(Duration::from_secs(1));
    }
    let errors = screen.errors();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(*errors[0].kind(), ErrorKind::Unsupported);
}

/// An open bottom drawer over `content`.
fn open_drawer<V: IntoView>(content: impl Fn() -> V + 'static) -> (Signal<bool>, View) {
    let open = signal(true);
    let drawer = dialog("Drawer", open)
        .kind(DialogKind::Drawer(Edge::Bottom))
        .content(content);
    (open, drawer.into_view())
}

#[test]
fn a_finger_scrolls_the_body_of_a_drawer_without_swiping_it() {
    let (screen, open) = mount(|| {
        open_drawer(|| {
            let rows = column((
                node()
                    .test_id("row")
                    .style(style().height(100).flex_shrink(0.0)),
                node().style(style().height(500).flex_shrink(0.0)),
            ));
            scroll(rows).test_id("list").style(style().height(200))
        })
    });
    screen.advance(Duration::from_secs(1));
    let list = screen.get_by_test_id("list").rect().expect("laid out");
    let row = || screen.get_by_test_id("row").rect().expect("laid out").y;
    let (x, y) = (list.center().x, list.center().y);
    let top = row();
    let finger = screen.contact_down(PointerKind::Touch, x, y);
    screen.contact_move(finger, x, y - 60.0);
    assert!(row() < top - 40.0, "{} from {top}", row());
    screen.contact_up(finger);
    screen.advance(Duration::from_secs(2));
    let scrolled = row();
    let finger = screen.contact_down(PointerKind::Touch, x, y);
    screen.contact_move(finger, x, y + 40.0);
    assert!(row() > scrolled + 20.0, "{} from {scrolled}", row());
    screen.contact_up(finger);
    screen.advance(Duration::from_secs(2));
    assert!(open.get_untracked());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_tap_that_moves_a_little_presses_a_button_in_a_drawer() {
    let (screen, (open, presses)) = mount(|| {
        let presses = signal(0);
        let (open, drawer) = open_drawer(move || {
            button("Add").on_press(move || presses.update(|count| *count += 1))
        });
        ((open, presses), drawer)
    });
    screen.advance(Duration::from_secs(1));
    let at = screen.get_by_role(Role::Button, "Add").rect();
    let at = at.expect("laid out").center();
    for (travel, expected) in [(1.0, 1), (5.0, 2)] {
        let finger = screen.contact_down(PointerKind::Touch, at.x, at.y);
        screen.contact_move(finger, at.x, at.y + travel);
        screen.contact_up(finger);
        assert_eq!(presses.get_untracked(), expected, "{travel} px");
    }
    let finger = screen.contact_down(PointerKind::Touch, at.x, at.y);
    screen.contact_move(finger, at.x, at.y + 12.0);
    screen.advance(Duration::from_millis(500));
    screen.contact_up(finger);
    assert_eq!(presses.get_untracked(), 2, "a swipe is no press");
    assert!(open.get_untracked());
    screen.advance(Duration::from_secs(1));
    let finger = screen.contact_down(PointerKind::Touch, at.x, at.y);
    screen.contact_move(finger, at.x, at.y + 200.0);
    screen.contact_up(finger);
    assert!(!open.get_untracked(), "a swipe may start on a button");
    assert_eq!(presses.get_untracked(), 2);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_drawer_that_rests_low_closes_by_a_share_of_what_it_shows() {
    let (screen, open) = mount(|| {
        let open = signal(true);
        let drawer = dialog("Drawer", open)
            .kind(DialogKind::Drawer(Edge::Bottom))
            .drag_handle(true)
            .snap_points([pct(25.0)])
            .content(|| text("Body"));
        (open, drawer)
    });
    screen.advance(Duration::from_secs(1));
    // A slow drag: its speed does not count.
    let drag = |travel: f64| {
        let handle = screen.get_by_role(Role::Group, "Drag to close").rect();
        let handle = handle.expect("laid out").center();
        screen.mouse_move(handle.x, handle.y);
        screen.mouse_down(MouseButton::Primary);
        screen.mouse_move(handle.x, handle.y + travel);
        screen.advance(Duration::from_millis(500));
        screen.mouse_up(MouseButton::Primary);
        screen.advance(Duration::from_secs(1));
    };
    drag(20.0);
    assert!(open.get_untracked());
    drag(100.0);
    assert!(!open.get_untracked());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_dialog_close_button_closes_the_surface_around_it() {
    for kind in [
        DialogKind::Modal,
        DialogKind::AlertModal,
        DialogKind::Sheet(Edge::Right),
        DialogKind::Drawer(Edge::Bottom),
        DialogKind::Popover,
    ] {
        let (screen, open) = mount(move || {
            let open = signal(false);
            let shown = dialog("Panel", open)
                .kind(kind)
                .closable(false)
                .content(|| text("Body"))
                .footer(|| dialog_close("Done"))
                .attach(button("Open"));
            (open, shown)
        });
        screen.get_by_role(Role::Button, "Open").click();
        screen.advance(Duration::from_secs(1));
        screen.get_by_role(Role::Button, "Done").click();
        assert!(!open.get_untracked(), "{kind:?}");
        screen.advance(Duration::from_secs(1));
        assert!(screen.query_by_text("Body").is_none(), "{kind:?}");
        assert!(screen.errors().is_empty(), "{:?}", screen.errors());
    }
}

#[test]
fn a_dialog_close_button_leaves_the_dialog_below_open() {
    let (screen, (outer, inner)) = mount(|| {
        let (outer, inner) = (signal(true), signal(true));
        let shown = dialog("Outer", outer).content(move || {
            dialog("Inner", inner)
                .content(|| dialog_close("Close the inner one"))
                .attach(button("Open the inner one"))
        });
        ((outer, inner), shown)
    });
    screen.advance(Duration::from_secs(1));
    screen
        .get_by_role(Role::Button, "Close the inner one")
        .click();
    assert!(!inner.get_untracked());
    assert!(outer.get_untracked());
}

#[test]
fn a_dialog_close_button_runs_its_own_press_first_and_stays_open_on_an_error() {
    let (screen, (open, valid)) = mount(|| {
        let (open, valid) = (signal(true), signal(false));
        let shown = dialog("Rename", open).footer(move || {
            dialog_close("Save").on_press(move || {
                if valid.get_untracked() {
                    assert!(open.get_untracked(), "the dialog closes after the press");
                    Ok(())
                } else {
                    Err(UiError::msg("a name is required"))
                }
            })
        });
        ((open, valid), shown)
    });
    screen.advance(Duration::from_secs(1));
    screen.get_by_role(Role::Button, "Save").click();
    assert!(open.get_untracked());
    valid.set(true);
    screen.get_by_role(Role::Button, "Save").click();
    assert!(!open.get_untracked());
}

#[test]
fn the_body_of_a_flush_popover_reaches_its_edges() {
    let margin = |flush: bool| {
        let (screen, ()) = mount(move || {
            let shown = dialog("Panel", signal(true))
                .kind(DialogKind::Popover)
                .hide_title(true)
                .flush(flush)
                .content(|| {
                    node()
                        .test_id("body")
                        .style(style().size(200, 100).flex_shrink(0))
                })
                .test_id("panel")
                .attach(button("Open"));
            ((), shown)
        });
        screen.advance(Duration::from_secs(1));
        let left = |id: &str| screen.get_by_test_id(id).rect().expect("laid out").x;
        left("body") - left("panel")
    };
    let (padded, flush) = (margin(false), margin(true));
    assert!(flush <= 1.0, "only the border: {flush}");
    assert!(padded > flush + 4.0, "{padded} against {flush}");
}
