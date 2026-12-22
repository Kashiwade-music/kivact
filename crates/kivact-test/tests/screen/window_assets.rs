//! Role: Every window takes in the images the App's shared asset store finishes.
//!
//! The windows of an App share one asset store, whose worker finishes an
//! image after the frame that first asked for it. Each window then draws,
//! measures and reports its own images, whichever window asked first. The
//! picture must equal the one of a store that has every image at once.

use kivact_core::state::{Signal, signal};
use kivact_core::style::{Align, Icon, style};
use kivact_core::view::{IntoView, View, column, icon, image, node_ref, row, text, window};
use kivact_style::asset::Asset;
use kivact_test::{MirrorMode, RenderOptions, Screen, Screenshot, render_with_handle};
use kivact_types::ImageStatus;

static DISC: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9" fill="#000"/></svg>"##;
static CROSS: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M4 4l16 16M20 4L4 20" stroke="#000" stroke-width="3"/></svg>"##;
static BAR: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="12"><rect width="48" height="12" fill="#2060c0"/></svg>"##;

/// The windows opened beside the main one.
const TITLES: [&str; 2] = ["Second", "Third"];

/// What a test changes: which windows are open, and the image they show.
#[derive(Clone, Copy)]
struct Handles {
    open: Signal<bool>,
    shown: Signal<Asset>,
}

fn options(background: bool) -> RenderOptions {
    let options = RenderOptions::default()
        .window_size(160, 80)
        .mirror(MirrorMode::Off);
    if background {
        options.background_assets()
    } else {
        options
    }
}

/// A main window without images, and two windows that show the same icons.
fn windows(open: bool) -> (Handles, View) {
    let handles = Handles {
        open: signal(open),
        shown: signal(Asset::from(DISC)),
    };
    let content = move || {
        row((icon(move || Icon::from(handles.shown.get())), image(BAR)))
            .style(style().padding(8.0).gap(8.0))
    };
    let view = column((
        text("main"),
        window(TITLES[0], handles.open).content(content),
        window(TITLES[1], handles.open).content(content),
    ));
    (handles, view.into_view())
}

fn start(background: bool, open: bool) -> (Screen, Handles) {
    render_with_handle(options(background), move || windows(open))
}

fn pictures(screen: &Screen) -> Vec<Screenshot> {
    TITLES
        .iter()
        .map(|title| screen.window(title).screenshot())
        .collect()
}

/// Do `act` with a store that has every image at once and with the
/// background store: every window shows the same picture.
#[track_caller]
fn assert_same_pictures(open: bool, act: impl Fn(&Screen, Handles)) {
    let shown = [false, true].map(|background| {
        let (screen, handles) = start(background, open);
        act(&screen, handles);
        let pictures = pictures(&screen);
        assert!(screen.errors().is_empty(), "{:?}", screen.errors());
        pictures
    });
    for (title, (at_once, background)) in TITLES.iter().zip(shown[0].iter().zip(&shown[1])) {
        assert!(at_once == background, "{title}: an image is missing");
    }
}

#[test]
fn windows_open_at_the_start_draw_their_images() {
    assert_same_pictures(true, |_, _| {});
}

#[test]
fn windows_opened_later_draw_their_images() {
    assert_same_pictures(false, |screen, handles| {
        handles.open.set(true);
        screen.run_until_idle();
    });
}

#[test]
fn a_window_on_a_display_with_another_scale_draws_sharp_images() {
    assert_same_pictures(true, |screen, _| {
        screen.window(TITLES[1]).set_scale(2.0);
    });
}

#[test]
fn a_window_without_a_surface_draws_the_new_image_when_it_is_back() {
    assert_same_pictures(true, |screen, handles| {
        let second = screen.window(TITLES[0]);
        second.lose_surface();
        handles.shown.set(Asset::from(CROSS));
        screen.run_until_idle();
        second.restore_surface();
    });
}

#[test]
fn every_window_draws_its_images_again_after_a_memory_warning() {
    assert_same_pictures(true, |screen, _| {
        for title in TITLES {
            // Other frames, so that the images count as unused.
            let window = screen.window(title);
            window.resize(170.0, 80.0);
            window.resize(180.0, 80.0);
        }
        screen.memory_warning();
        for title in TITLES {
            screen.window(title).set_scale(1.5);
        }
    });
}

#[test]
fn every_window_measures_and_reports_its_images() {
    let (screen, failures) = render_with_handle(options(true), || {
        let failures = signal(0);
        let content = move || {
            let bar = node_ref();
            let status = bar.image_status();
            column((
                image(BAR).test_id("bar").node_ref(bar),
                text(move || format!("{:?}", status.get())),
                image("missing.png").on_image_error(move |_| failures.update(|n| *n += 1)),
            ))
            .style(style().align_items(Align::Start))
        };
        let view = column((
            text("main"),
            window(TITLES[0], signal(true)).content(content),
            window(TITLES[1], signal(true)).content(content),
        ));
        (failures, view)
    });
    for title in TITLES {
        let window = screen.window(title);
        window.get_by_text(&format!("{:?}", ImageStatus::Ready));
        let rect = window.get_by_test_id("bar").rect().expect("laid out");
        assert_eq!((rect.width, rect.height), (48.0, 12.0), "{title}");
    }
    screen.run_until_idle();
    assert_eq!(failures.get_untracked(), 2, "each window reports its image");
}
