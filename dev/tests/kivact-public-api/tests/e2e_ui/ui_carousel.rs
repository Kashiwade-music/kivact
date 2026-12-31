//! Role: Verify carousel selection through native keyboard and scrolling input.
use kivact::prelude::*;
use kivact::ui::{CarouselAlign, CarouselMode, carousel};
use kivact_public_api_tests::support::mount;
use std::time::Duration;
#[test]
fn carousel_moves_with_arrows_and_reports_the_index() {
    let (screen, index) = mount(|| {
        let index = signal(0usize);
        (
            index,
            carousel(index, (text("One"), text("Two"), text("Three")))
                .looping(true)
                .style(style().width(240).height(180)),
        )
    });
    screen.get_by_role(Role::Group, "Carousel").focus();
    screen.press_key(Key::ArrowRight);
    assert_eq!(index.get_untracked(), 1);
    screen.press_key(Key::ArrowLeft);
    screen.press_key(Key::ArrowLeft);
    assert_eq!(index.get_untracked(), 2);
    screen.get_by_role(Role::Button, "Next slide").click();
    assert_eq!(index.get_untracked(), 0);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
#[test]
fn carousel_scroll_mode_snaps_to_a_slide() {
    let (screen, index) = mount(|| {
        let index = signal(0usize);
        (
            index,
            carousel(index, (text("One"), text("Two"), text("Three")))
                .mode(CarouselMode::Scroll)
                .items_per_view(1.0)
                .style(style().width(240).height(180)),
        )
    });
    screen.get_by_text("One").scroll(180.0, 0.0);
    screen.advance(Duration::from_millis(200));
    assert_eq!(index.get_untracked(), 1);
    screen.get_by_role(Role::Button, "Next slide").click();
    assert_eq!(index.get_untracked(), 2);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_carousel_opens_at_its_initial_slide() {
    let (screen, _index) = mount(|| {
        let index = signal(2usize);
        (
            index,
            carousel(index, (text("One"), text("Two"), text("Three")))
                .mode(CarouselMode::Scroll)
                .items_per_view(1.0)
                .style(style().width(240).height(180)),
        )
    });
    let root = screen
        .get_by_role(Role::Group, "Carousel")
        .accessibility_bounds()
        .expect("carousel bounds");
    let slide = screen
        .get_by_role(Role::Group, "Slide 3 / 3")
        .accessibility_bounds()
        .expect("slide 3 bounds");
    assert!(
        slide.x >= root.x && slide.right() <= root.right(),
        "slide 3 at {slide:?} is outside the viewport {root:?}"
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_carousel_centers_the_current_slide_between_its_neighbours() {
    let (screen, index) = mount(|| {
        let index = signal(2usize);
        let slides: Vec<_> = (1..=5).map(|at| text(at.to_string())).collect();
        (
            index,
            carousel(index, slides)
                .items_per_view(3.0)
                .gap(0.0)
                .align(CarouselAlign::Center)
                .style(style().width(300).height(100)),
        )
    });
    screen.advance(Duration::from_secs(1));
    let root = screen
        .get_by_role(Role::Group, "Carousel")
        .accessibility_bounds()
        .expect("carousel bounds");
    let slide = screen
        .get_by_role(Role::Group, "Slide 3 / 5")
        .accessibility_bounds()
        .expect("slide 3 bounds");
    let (middle, of_slide) = (root.x + root.width / 2.0, slide.x + slide.width / 2.0);
    assert!((middle - of_slide).abs() < 1.0, "{slide:?} in {root:?}");
    screen.get_by_role(Role::Button, "Next slide").click();
    assert_eq!(index.get_untracked(), 3);
    assert!(
        screen.get_by_role(Role::Button, "Next slide").is_disabled(),
        "the last slide is in view"
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn autoplay_moves_on_and_starts_again_but_rests_under_the_pointer_and_the_focus() {
    let (screen, index) = mount(|| {
        let index = signal(0usize);
        (
            index,
            column((
                carousel(index, (text("One"), text("Two")))
                    .autoplay(Duration::from_secs(1))
                    .style(style().width(240).height(180)),
                button("Outside"),
            )),
        )
    });
    let outside = screen.get_by_role(Role::Button, "Outside");
    outside.hover();
    screen.advance(Duration::from_millis(1100));
    assert_eq!(index.get_untracked(), 1);
    screen.advance(Duration::from_millis(1000));
    assert_eq!(index.get_untracked(), 0, "the first slide follows the last");
    screen.get_by_role(Role::Group, "Carousel").hover();
    screen.advance(Duration::from_secs(3));
    assert_eq!(index.get_untracked(), 0, "it rests under the pointer");
    outside.hover();
    screen.get_by_role(Role::Group, "Carousel").focus();
    screen.advance(Duration::from_secs(3));
    assert_eq!(index.get_untracked(), 0, "it rests with the focus");
    outside.focus();
    screen.advance(Duration::from_millis(1100));
    assert_eq!(index.get_untracked(), 1);
    screen.set_reduced_motion(true);
    screen.advance(Duration::from_secs(3));
    assert_eq!(index.get_untracked(), 1, "it rests under reduced motion");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
