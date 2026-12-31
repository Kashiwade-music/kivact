//! Role: Tests the radio group, slider, toast region and splitter of `kivact::ui`.
//!
//! On real windows through the public API: their roles, names and values,
//! the keys, the pointer and assistive technology that edit them, the edits
//! they report (`EditPhase`) and the value a canceled drag writes back, and
//! their layout and keys in a right-to-left subtree.

use kivact::interaction::use_toaster;
use kivact::view::{EditPhase, Orientation};
use std::cell::RefCell;
use std::rc::Rc;

use kivact::interaction::{InteractionPolicy, ScalarRange, SwitchPolicy};
use kivact::prelude::*;
use kivact::test::{MirrorMode, RenderOptions};
use kivact::ui::splitter;
use kivact::ui::theme::ButtonTheme;
use kivact::view::{A11yAction, PointerKind};
use kivact_public_api_tests::support::{mount, mount_with};

use EditPhase::{Begin, Cancel, Commit};

type Log = Rc<RefCell<Vec<EditPhase>>>;

fn options() -> RenderOptions {
    RenderOptions::from_env()
        .mirror(MirrorMode::Required)
        .reduced_motion()
}

fn logger(log: &Log) -> impl Fn(EditPhase) + 'static {
    let log = log.clone();
    move |phase| log.borrow_mut().push(phase)
}

// ---------------------------------------------------------------------------
// Radio group.

fn sizes() -> Vec<ListItem<&'static str>> {
    vec![
        ListItem::new("s", "Small"),
        ListItem::new("m", "Medium").with_description("The usual"),
        ListItem::new("x", "Huge").disabled(true),
        ListItem::new("l", "Large"),
    ]
}

#[test]
fn a_radio_group_chooses_by_keys_pointer_and_invoke_each_choice_one_edit() {
    let log = Log::default();
    let seen = log.clone();
    let (screen, value) = mount_with(options(), move || {
        let value = signal(Some("m"));
        let view = column((
            button("Before"),
            radio_group("Size", sizes(), value).on_edit(logger(&seen)),
        ));
        (value, view)
    });
    let group = screen.get_by_role(Role::RadioGroup, "Size");
    assert_eq!(group.children().len(), 4);
    assert_eq!(
        screen.get_by_role(Role::RadioButton, "Medium").checked(),
        Some(CheckedState::Checked)
    );
    screen.find_by_text("The usual");
    // Tab enters at the chosen option; the arrows choose and skip the
    // disabled one.
    screen.get_by_role(Role::Button, "Before").focus();
    screen.press_tab(false);
    assert!(screen.get_by_role(Role::RadioButton, "Medium").is_focused());
    screen.press_key(Key::ArrowDown);
    assert_eq!(value.get_untracked(), Some("l"));
    assert!(screen.get_by_role(Role::RadioButton, "Large").is_focused());
    screen.press_key(Key::ArrowUp);
    assert_eq!(value.get_untracked(), Some("m"));
    screen.get_by_role(Role::RadioButton, "Small").click();
    assert_eq!(value.get_untracked(), Some("s"));
    screen
        .get_by_role(Role::RadioButton, "Large")
        .a11y(A11yAction::Activate);
    assert_eq!(value.get_untracked(), Some("l"));
    assert_eq!(
        *log.borrow(),
        [Begin, Commit, Begin, Commit, Begin, Commit, Begin, Commit],
        "each choice is a whole edit; nothing is left to cancel"
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn an_invalid_radio_group_reports_invalid_to_its_option_recipes() {
    let (screen, ()) = mount_with(options(), move || {
        let invalid = signal(true);
        let view = column((
            radio_group("Size", sizes(), signal(None::<&'static str>))
                .invalid(move || invalid.get())
                .item(|item, state| {
                    text(move || {
                        let mark = if state.get().invalid {
                            "invalid"
                        } else {
                            "valid"
                        };
                        format!("{} {mark}", item.get().label())
                    })
                }),
            button("Fix").on_press(move || invalid.set(false)),
        ));
        ((), view)
    });
    screen.find_by_text("Small invalid");
    screen.find_by_text("Large invalid");
    screen.get_by_role(Role::Button, "Fix").click();
    screen.find_by_text("Small valid");
    assert!(screen.query_by_text("Small invalid").is_none());
    assert!(screen.errors().is_empty());
}

// ---------------------------------------------------------------------------
// Slider.

#[test]
fn a_slider_steps_by_keys_and_actions_and_a_canceled_drag_writes_the_start_back() {
    let log = Log::default();
    let seen = log.clone();
    let (screen, value) = mount_with(options(), move || {
        let value = signal(40.0);
        let view = slider(value)
            .label("Volume")
            .on_edit(logger(&seen))
            .test_id("volume")
            .style(style().width(220));
        (value, column(view).style(style().padding(20)))
    });
    let thumb = screen.get_by_role(Role::Slider, "Volume");
    assert_eq!(thumb.value_range(), (Some(0.0), Some(100.0), Some(40.0)));
    thumb.focus();
    screen.press_key(Key::ArrowRight);
    assert_eq!(value.get_untracked(), 41.0);
    screen.press_key(Key::End);
    assert_eq!(value.get_untracked(), 100.0);
    thumb.a11y(A11yAction::Decrement);
    assert_eq!(value.get_untracked(), 99.0);
    thumb.a11y_set_value("25");
    assert_eq!(value.get_untracked(), 25.0);
    assert_eq!(
        *log.borrow(),
        [Begin, Commit, Begin, Commit, Begin, Commit, Begin, Commit]
    );
    log.borrow_mut().clear();
    // The thumb sits at its fraction along the track.
    let track = screen.get_by_test_id("volume").rect().expect("laid out");
    let at = thumb.rect().expect("laid out");
    let center = at.x + at.width / 2.0;
    let expected = track.x + at.width / 2.0 + 0.25 * (track.width - at.width);
    assert!((center - expected).abs() <= 1.0, "{center} vs {expected}");
    // A press on the track moves the value; Escape during the drag writes
    // the value from before the press back.
    screen.mouse_move(track.x + track.width - 1.0, track.y + track.height / 2.0);
    screen.mouse_down(MouseButton::Primary);
    assert_eq!(value.get_untracked(), 100.0);
    screen.press_key(Key::Escape);
    assert_eq!(value.get_untracked(), 25.0);
    screen.mouse_up(MouseButton::Primary);
    assert_eq!(*log.borrow(), [Begin, Cancel]);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_slider_of_two_values_names_its_thumbs_keeps_them_apart_and_cancels_both() {
    let log = Log::default();
    let seen = log.clone();
    let (screen, (low, high)) = mount_with(options(), move || {
        let (low, high) = (signal(20.0), signal(60.0));
        let view = slider([low, high])
            .label("Price")
            .on_edit(logger(&seen))
            .test_id("price")
            .style(style().width(220));
        ((low, high), column(view).style(style().padding(20)))
    });
    screen.get_by_role(Role::Group, "Price");
    let minimum = screen.get_by_role(Role::Slider, "Minimum");
    screen.get_by_role(Role::Slider, "Maximum");
    minimum.focus();
    minimum.a11y_set_value("90");
    assert_eq!(
        low.get_untracked(),
        60.0,
        "the low end stops at the high one"
    );
    assert_eq!(high.get_untracked(), 60.0);
    log.borrow_mut().clear();
    let track = screen.get_by_test_id("price").rect().expect("laid out");
    screen.mouse_move(track.x + track.width - 1.0, track.y + track.height / 2.0);
    screen.mouse_down(MouseButton::Primary);
    assert_eq!(high.get_untracked(), 100.0, "the nearest thumb follows");
    screen.press_key(Key::Escape);
    assert_eq!((low.get_untracked(), high.get_untracked()), (60.0, 60.0));
    screen.mouse_up(MouseButton::Primary);
    assert_eq!(*log.borrow(), [Begin, Cancel]);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

// ---------------------------------------------------------------------------
// Splitter.

fn sidebar() -> ScalarRange {
    ScalarRange::new(100.0, 300.0).expect("a valid range")
}

#[test]
fn a_splitter_sizes_the_leading_pane_by_keys_drag_and_actions_and_cancels_a_drag() {
    let log = Log::default();
    let seen = log.clone();
    let (screen, size) = mount_with(options(), move || {
        let size = signal(200.0);
        let view = splitter("Sidebar width", size, sidebar())
            .start(node().test_id("start").style(style().flex_grow(1)))
            .end(node().test_id("end").style(style().flex_grow(1)))
            .on_edit(logger(&seen))
            .style(style().size(500, 100));
        (size, view)
    });
    let handle = screen.get_by_role(Role::Splitter, "Sidebar width");
    assert_eq!(handle.orientation(), Orientation::Vertical);
    let start = screen.get_by_test_id("start").rect().expect("laid out");
    assert_eq!(start.width, 200.0);
    handle.focus();
    screen.press_key(Key::ArrowRight);
    assert_eq!(size.get_untracked(), 202.0);
    handle.a11y(A11yAction::Increment);
    assert_eq!(size.get_untracked(), 204.0);
    screen.press_key(Key::Home);
    assert_eq!(size.get_untracked(), 100.0);
    assert_eq!(
        screen
            .get_by_test_id("start")
            .rect()
            .expect("laid out")
            .width,
        100.0
    );
    assert_eq!(*log.borrow(), [Begin, Commit, Begin, Commit, Begin, Commit]);
    log.borrow_mut().clear();
    let at = handle.rect().expect("laid out");
    let (x, y) = (at.x + at.width / 2.0, at.y + at.height / 2.0);
    screen.mouse_move(x, y);
    screen.mouse_down(MouseButton::Primary);
    screen.mouse_move(x + 60.0, y);
    assert_eq!(size.get_untracked(), 160.0);
    screen.press_key(Key::Escape);
    assert_eq!(size.get_untracked(), 100.0, "Escape writes the start back");
    screen.mouse_up(MouseButton::Primary);
    assert_eq!(*log.borrow(), [Begin, Cancel]);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

// ---------------------------------------------------------------------------
// Toast region.

#[test]
fn a_toast_region_shows_toasts_and_their_close_action_and_escape_dismiss_them() {
    let (screen, ran) = mount_with(options(), || {
        let toaster = use_toaster();
        let ran = signal(0);
        let view = column((
            button("Save").on_press(move || {
                toaster.push(
                    Toast::new("Saved")
                        .description("All changes are on disk")
                        .duration(None)
                        .action("Undo", move || ran.update(|n| *n += 1)),
                );
            }),
            toast_region(toaster),
        ));
        (ran, view)
    });
    assert_eq!(
        screen.all_by_role(Role::Group, "").len(),
        2,
        "both live regions"
    );
    screen.get_by_role(Role::Button, "Save").click();
    let toast = screen.get_by_role(Role::Status, "Saved");
    screen.find_by_text("All changes are on disk");
    screen.get_by_role(Role::Button, "Undo").click();
    assert_eq!(ran.get_untracked(), 1);
    assert!(
        screen.query_by_role(Role::Status, "Saved").is_none(),
        "the action dismisses it"
    );
    let _ = toast;
    screen.get_by_role(Role::Button, "Save").click();
    screen.get_by_role(Role::Button, "Close").click();
    assert!(screen.query_by_role(Role::Status, "Saved").is_none());
    screen.get_by_role(Role::Button, "Save").click();
    screen.get_by_role(Role::Button, "Close").focus();
    screen.press_key(Key::Escape);
    assert!(screen.query_by_role(Role::Status, "Saved").is_none());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_switch_drag_commits_once_and_vertical_or_cancelled_contacts_do_not_toggle() {
    let options = RenderOptions::with_theme(Theme::light().with(InteractionPolicy {
        switch: SwitchPolicy { drag: true },
        ..InteractionPolicy::default()
    }));
    let (screen, (on, writes)) = mount_with(options, || {
        let on = signal(false);
        let writes = signal(0);
        let value = binding(on, move |next| {
            writes.update(|count| *count += 1);
            on.set(next);
        });
        ((on, writes), kivact::ui::switch("Notifications", value))
    });
    let control = screen.get_by_role(Role::Switch, "Notifications");
    let bounds = control.accessibility_bounds().unwrap();
    let (x, y) = (bounds.x + 14.0, bounds.y + bounds.height / 2.0);
    let touch = || screen.contact_down(PointerKind::Touch, x, y);
    let finger = touch();
    assert!(!on.get_untracked());
    screen.contact_up(finger);
    assert!(on.get_untracked());
    assert_eq!(writes.get_untracked(), 1);
    let finger = touch();
    screen.contact_move(finger, x, y + 24.0);
    screen.contact_up(finger);
    assert!(on.get_untracked());
    assert_eq!(writes.get_untracked(), 1);
    let finger = touch();
    screen.contact_move(finger, x + 30.0, y);
    screen.contact_cancel(finger);
    assert!(on.get_untracked());
    assert_eq!(writes.get_untracked(), 1);
    control.press_key(Key::Space);
    assert!(!on.get_untracked());
    assert_eq!(writes.get_untracked(), 2);
    control.press_key(Key::Enter);
    assert!(!on.get_untracked());
    assert_eq!(writes.get_untracked(), 2);
    let finger = touch();
    screen.contact_move(finger, x + 28.0, y);
    screen.contact_move(finger, x + 30.0, y);
    assert!(!on.get_untracked());
    screen.contact_move(finger, x - 3.0, y);
    screen.contact_up(finger);
    assert!(
        !on.get_untracked(),
        "a drag that flips and returns keeps the starting side"
    );
    assert_eq!(writes.get_untracked(), 2);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

// ---------------------------------------------------------------------------
// Button.

#[test]
fn an_icon_button_is_named_by_its_label_and_hides_it() {
    let (screen, ()) = mount(|| ((), icon_button("x", "Close").test_id("close")));
    let close = screen.get_by_test_id("close");
    assert_eq!(close.role(), Some(Role::Button));
    assert_eq!(close.name(), "Close");
    assert!(
        screen.query_by_text("Close").is_none(),
        "the label is not drawn until the tooltip opens"
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_busy_button_is_not_pressed_even_when_its_caller_enables_it() {
    let (screen, pressed) = mount(|| {
        let pressed = signal(0u32);
        (
            pressed,
            button("Save")
                .busy(true)
                .disabled(false)
                .on_press(move || pressed.update(|n| *n += 1)),
        )
    });
    let save = screen.get_by_role(Role::Button, "Save");
    assert!(save.is_disabled(), "a busy button is disabled");
    // A plain click refuses a disabled element; the press still lands on it.
    save.force_click();
    assert_eq!(pressed.get_untracked(), 0);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_busy_spinner_shows_after_its_reveal_delay() {
    // The spinner waits 225 ms, then fades in over 125 ms: nothing of it is
    // drawn before the delay, and it is drawn once the delay has passed.
    let theme = Theme::light()
        .set(&kivact::ui::theme::button::BUSY_REVEAL_DELAY_MS_VAR, 225.0)
        .set(&kivact::ui::theme::button::BUSY_REVEAL_FADE_MS_VAR, 125.0)
        .with(ButtonTheme::default().busy(|_, _, _| {
            kivact::style::style()
                .position(kivact::style::Position::Absolute)
                .top(0)
                .left(0)
                .size(16, 16)
                .background(kivact::style::rgb(0xff0000))
        }));
    let screen =
        kivact::test::render_with(kivact::test::RenderOptions::default().theme(theme), || {
            button("Loading example").busy(true)
        });
    // The spinner is tinted by the disabled busy button, so its red is
    // tested by range, not by the exact value.
    let spinner_is_visible = || {
        screen.screenshot().pixels.iter().any(|&p| {
            let (r, g, b) = ((p >> 16) & 0xff, (p >> 8) & 0xff, p & 0xff);
            r >= 200 && g <= 160 && b <= 160
        })
    };
    assert!(!spinner_is_visible());
    screen.advance(std::time::Duration::from_millis(224));
    assert!(!spinner_is_visible());
    screen.advance(std::time::Duration::from_millis(176));
    assert!(spinner_is_visible());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn the_root_content_and_icon_recipes_read_the_same_variant() {
    type Seen = std::sync::Arc<std::sync::Mutex<Vec<Option<ButtonVariant>>>>;
    let seen: Seen = Seen::default();
    let (root, content, icon) = (seen.clone(), seen.clone(), seen.clone());
    let theme = Theme::light().with(
        ButtonTheme::default()
            .root(move |_, look, base| {
                root.lock().unwrap().push(look.variant::<ButtonVariant>());
                base
            })
            .content(move |_, look, base| {
                content
                    .lock()
                    .unwrap()
                    .push(look.variant::<ButtonVariant>());
                base
            })
            .icon(move |_, look, base| {
                icon.lock().unwrap().push(look.variant::<ButtonVariant>());
                base
            }),
    );
    let screen =
        kivact::test::render_with(kivact::test::RenderOptions::default().theme(theme), || {
            icon_button("x", "Close").variant(ButtonVariant::Danger)
        });
    let seen = seen.lock().unwrap();
    assert!(!seen.is_empty());
    assert!(
        seen.iter().all(|v| *v == Some(ButtonVariant::Danger)),
        "{:?}",
        seen
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_slider_of_three_values_moves_the_thumb_next_to_the_press_between_its_neighbours() {
    let (screen, values) = mount_with(options(), || {
        let values = [signal(10.0), signal(50.0), signal(90.0)];
        (
            values,
            slider(values)
                .label("Bands")
                .test_id("bands")
                .style(style().width(220)),
        )
    });
    let read = || values.map(|value| value.get_untracked());
    for name in ["Value 1", "Value 2", "Value 3"] {
        screen.get_by_role(Role::Slider, name);
    }
    let track = screen.get_by_test_id("bands").rect().expect("laid out");
    screen.click_at(track.x + track.width * 0.6, track.y + track.height / 2.0);
    let [low, middle, high] = read();
    assert_eq!((low, high), (10.0, 90.0));
    assert!((middle - 60.0).abs() <= 2.0, "{middle}");
    // The middle thumb stops at the one after it.
    screen.press_key(Key::End);
    screen.run_until_idle();
    assert_eq!(read(), [10.0, 90.0, 90.0]);
}

#[test]
fn a_disabled_radio_group_disables_every_option() {
    let (screen, value) = mount_with(options(), || {
        let value = signal(Some("m"));
        (value, radio_group("Size", sizes(), value).disabled(true))
    });
    let small = screen.get_by_role(Role::RadioButton, "Small");
    assert!(small.is_disabled());
    small.force_click();
    assert_eq!(value.get_untracked(), Some("m"));
}

#[test]
fn a_text_area_wraps_and_grows_with_its_text() {
    let (screen, value) = mount_with(options(), || {
        let value = signal(String::new());
        let area = text_area(value)
            .label("Notes")
            .rows(1..=20)
            .style(style().width(200));
        (value, area)
    });
    let height = || {
        let notes = screen.get_by_role(Role::TextBox, "Notes");
        notes.rect().expect("laid out").height
    };
    let empty = height();
    value.set("many words in one long line ".repeat(20));
    screen.run_until_idle();
    assert!(height() > empty, "the line wraps, and the area is higher");
}

#[test]
fn an_input_group_names_the_number_input_in_it() {
    let range = ScalarRange::new(0.0, 10.0).expect("valid range");
    let (screen, ()) = mount_with(options(), move || {
        let copies = kivact::ui::number_input(signal(2.0), range);
        ((), kivact::ui::input_group(copies).label("Copies"))
    });
    screen.get_by_role(Role::SpinButton, "Copies");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn toggle_group_items_take_content_and_modifiers_of_the_caller() {
    let (screen, chosen) = mount_with(options(), || {
        let chosen = signal(Some("a"));
        let items = vec![ListItem::new("a", "First"), ListItem::new("b", "Second")];
        let view = kivact::ui::toggle_group("Letters", items, chosen)
            .item(|item, _| text(move || item.get().key().to_uppercase()).into_view())
            .item_node(|node, item, _| {
                node.test_id(format!("item-{}", item.get_untracked().key()))
                    .style(style().width(90))
            });
        (chosen, view)
    });
    screen.get_by_text("B");
    let second = screen.get_by_test_id("item-b");
    assert_eq!(second.rect().expect("laid out").width, 90.0);
    second.click();
    assert_eq!(chosen.get_untracked(), Some("b"));
}

#[test]
fn disabling_a_group_or_a_date_control_disables_everything_in_it() {
    let (screen, disabled) = mount_with(options(), || {
        let disabled = signal(true);
        let group = kivact::ui::input_group(
            kivact::ui::text_input(signal("kivact".to_owned())).label("Search"),
        )
        .end(button("Go"));
        let view = column((
            group.label("Site").disabled(disabled),
            kivact::ui::date_input(signal(None))
                .label("Due")
                .picker_label("Pick the due date")
                .disabled(disabled),
            kivact::ui::date_range_input(signal(None))
                .picker_label("Pick the stay")
                .disabled(disabled),
            kivact::ui::time_input(signal(None))
                .label("Alarm")
                .picker_label("Pick the alarm")
                .disabled(disabled),
        ));
        (disabled, view)
    });
    let controls = [
        (Role::TextBox, "Search"),
        (Role::Button, "Go"),
        (Role::TextBox, "Due"),
        (Role::Button, "Pick the due date"),
        (Role::TextBox, "Start date"),
        (Role::TextBox, "End date"),
        (Role::Button, "Pick the stay"),
        (Role::TextBox, "Alarm"),
        (Role::Button, "Pick the alarm"),
    ];
    for (role, name) in controls {
        assert!(screen.get_by_role(role, name).is_disabled(), "{name}");
    }
    disabled.set(false);
    screen.run_until_idle();
    for (role, name) in controls {
        assert!(!screen.get_by_role(role, name).is_disabled(), "{name}");
    }
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn an_input_group_names_the_select_and_the_combobox_in_it() {
    let (screen, ()) = mount_with(options(), || {
        let size = select(sizes(), signal(None::<&'static str>));
        let search = kivact::ui::combobox(sizes(), signal(None::<&'static str>));
        let view = column((
            kivact::ui::input_group(size).label("Shirt"),
            kivact::ui::input_group(search).label("Shoes"),
        ));
        ((), view)
    });
    screen.get_by_role(Role::ComboBox, "Shirt");
    screen.get_by_role(Role::ComboBox, "Shoes");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn every_control_takes_the_size_of_the_group_around_it() {
    fn controls(size: Option<ControlSize>) -> impl IntoView {
        let range = ScalarRange::new(0.0, 10.0).expect("valid range");
        let id = move |name: &str| match size {
            Some(_) => format!("own-{name}"),
            None => format!("group-{name}"),
        };
        let (number, group) = (
            kivact::ui::number_input(signal(2.0), range).label("Copies"),
            kivact::ui::input_group(kivact::ui::text_input(signal(String::new()))).label("Site"),
        );
        let (date, time) = (
            kivact::ui::date_input(signal(None)).label("Due"),
            kivact::ui::time_input(signal(None)).label("Alarm"),
        );
        let list = menu("Edit", [MenuEntry::item("cut", "Cut")]);
        match size {
            Some(size) => column((
                number.size(size).test_id(id("number")),
                group.size(size).test_id(id("group")),
                date.size(size).test_id(id("date")),
                time.size(size).test_id(id("time")),
                list.size(size).test_id(id("menu")),
            )),
            None => column((
                number.test_id(id("number")),
                group.test_id(id("group")),
                date.test_id(id("date")),
                time.test_id(id("time")),
                list.test_id(id("menu")),
            )),
        }
    }
    let (screen, ()) = mount_with(options(), || {
        let around = kivact::ui::provide_control_size(ControlSize::Large, || controls(None));
        ((), column((around, controls(Some(ControlSize::Large)))))
    });
    for name in ["number", "group", "date", "time", "menu"] {
        let height = |id: String| screen.get_by_test_id(&id).rect().expect("laid out").height;
        assert_eq!(
            height(format!("group-{name}")),
            height(format!("own-{name}")),
            "{name}"
        );
    }
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
