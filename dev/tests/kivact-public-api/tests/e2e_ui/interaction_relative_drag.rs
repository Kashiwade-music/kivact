//! Role: Tests for a scalar's relative drag and wheel steps.
//!
//! A dial of `use_scalar` edited by `relative_drag`, `wheel` and `wheel_by`: the dead
//! zone, travel past an end, the fine key inside one step and a wheel step of its own.

use kivact::interaction::{Overshoot, RelativeDrag, ScalarApi, ScalarRange, use_scalar};
use kivact::prelude::*;
use kivact::test::Screen;
use kivact::view::EditPhase::{self, Begin, Cancel, Commit};
use kivact::view::{KeyCode, Modifiers, Orientation};
use kivact_public_api_tests::support::mount;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<EditPhase>>>;

/// The middle of the dial, which fills a 100 px square at the window's corner.
const MIDDLE: f64 = 50.0;

fn dial(scalar: ScalarApi, drag: RelativeDrag, clicks: Signal<u32>) -> impl Element {
    let drag = scalar
        .relative_drag(drag)
        .on_click(move || clicks.update(|clicks| *clicks += 1));
    node()
        .role(Role::Slider)
        .name("Dial")
        .focusable(true)
        .style(style().size(100, 100))
        .part(drag.source())
}

/// A dial from 0 to 100 at 50 whose value moves one unit per pixel upward.
fn mounted(step: Option<f64>, options: fn(RelativeDrag) -> RelativeDrag) -> Dial {
    let log = Log::default();
    let seen = log.clone();
    let (screen, (value, clicks)) = mount(move || {
        let (value, clicks) = (signal(50.0), signal(0));
        let range = ScalarRange::new(0.0, 100.0).expect("invariant: finite range");
        let range = step.map_or(range, |step| range.with_step(step).expect("valid step"));
        let scalar = use_scalar(value, range).on_edit(move |phase| seen.borrow_mut().push(phase));
        let drag = options(RelativeDrag::across(Orientation::Vertical, 100.0));
        ((value, clicks), dial(scalar, drag, clicks))
    });
    screen.mouse_move(MIDDLE, MIDDLE);
    screen.mouse_down(MouseButton::Primary);
    Dial {
        screen,
        value,
        clicks,
        log,
    }
}

/// A dial with the primary button held in its middle.
struct Dial {
    screen: Screen,
    value: Signal<f64>,
    clicks: Signal<u32>,
    log: Log,
}

impl Dial {
    /// Move the pointer to `up` pixels above the press and read the value.
    fn at(&self, up: f64) -> f64 {
        self.screen.mouse_move(MIDDLE, MIDDLE - up);
        (self.value.get_untracked() * 1e6).round() / 1e6
    }

    /// Release the button and read how many clicks were reported.
    fn release(self) -> u32 {
        self.screen.mouse_up(MouseButton::Primary);
        let errors = self.screen.errors();
        assert!(errors.is_empty(), "{errors:?}");
        self.clicks.get_untracked()
    }
}

#[test]
fn a_press_inside_the_dead_zone_is_a_click() {
    let dial = mounted(None, |drag| drag);
    assert_eq!(dial.at(2.0), 50.0);
    assert_eq!(dial.release(), 1);

    let dial = mounted(None, |drag| drag);
    assert_eq!(dial.at(3.0), 53.0, "travel inside the zone counts after it");
    assert_eq!(dial.at(1.0), 51.0, "the zone applies before the first move");
    assert_eq!(dial.release(), 0);
}

#[test]
fn without_a_dead_zone_the_first_pixel_moves_the_value() {
    let dial = mounted(None, |drag| RelativeDrag {
        dead_zone: 0.0,
        ..drag
    });
    assert_eq!(dial.at(1.0), 51.0);
    dial.release();
}

#[test]
fn travel_past_an_end_is_kept_or_dropped() {
    let kept = mounted(None, |drag| drag);
    assert_eq!(kept.at(80.0), 100.0);
    assert_eq!(kept.at(60.0), 100.0, "the pointer is still past the end");
    assert_eq!(kept.at(40.0), 90.0);
    kept.release();

    let dropped = mounted(None, |drag| RelativeDrag {
        overshoot: Overshoot::Drop,
        ..drag
    });
    assert_eq!(dropped.at(80.0), 100.0);
    assert_eq!(dropped.at(60.0), 80.0, "the value turns with the pointer");
    assert_eq!(dropped.at(-90.0), 0.0);
    assert_eq!(dropped.at(-80.0), 10.0);
    dropped.release();
}

#[test]
fn a_fine_key_keeps_the_travel_inside_one_step() {
    let dial = mounted(Some(10.0), |drag| drag);
    assert_eq!(dial.at(4.0), 50.0, "not half a step yet");
    let ctrl = Modifiers {
        ctrl: true,
        ..Modifiers::default()
    };
    dial.screen
        .key_down(Key::Unidentified, KeyCode::ControlLeft, ctrl);
    assert_eq!(dial.at(4.0), 50.0, "the key alone moves nothing");
    assert_eq!(dial.at(16.0), 60.0, "4 px and 12 fine px pass half a step");
    dial.release();
}

#[test]
fn escape_writes_the_start_back_after_a_dropped_overshoot() {
    let dial = mounted(None, |drag| RelativeDrag {
        overshoot: Overshoot::Drop,
        ..drag
    });
    assert_eq!(dial.at(80.0), 100.0);
    dial.screen.press_key(Key::Escape);
    assert_eq!(dial.value.get_untracked(), 50.0);
    assert_eq!(*dial.log.borrow(), [Begin, Cancel]);
    dial.release();
}

#[test]
fn wheel_by_moves_its_own_step_for_every_whole_notch() {
    let log = Log::default();
    let seen = log.clone();
    let (screen, value) = mount(move || {
        let value = signal(50.0);
        let scalar = use_scalar(value, 0.0..=100.0)
            .key_step(10.0)
            .expect("valid step")
            .on_edit(move |phase| seen.borrow_mut().push(phase));
        let dial = node()
            .role(Role::Slider)
            .name("Dial")
            .style(style().size(100, 100))
            .on_wheel_default(move |event: WheelEvent| scalar.wheel_by(&event, 2.5));
        (value, dial)
    });
    let dial = screen.get_by_role(Role::Slider, "Dial");
    dial.scroll(0.0, -40.0);
    assert_eq!(value.get_untracked(), 50.0, "not a whole notch yet");
    assert!(log.borrow().is_empty());
    dial.scroll(0.0, -20.0);
    assert_eq!(value.get_untracked(), 52.5);
    dial.scroll(0.0, 120.0);
    assert_eq!(value.get_untracked(), 47.5, "two notches down");
    assert_eq!(*log.borrow(), [Begin, Commit, Begin, Commit]);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
