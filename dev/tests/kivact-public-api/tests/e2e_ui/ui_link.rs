//! Role: Verify links on their own and links inside a paragraph that wraps.
use kivact::prelude::*;
use kivact::ui::{link, link_span, link_text};
use kivact_public_api_tests::support::mount;

#[test]
fn a_link_activates_on_a_click_and_enter_but_not_on_space() {
    let (screen, presses) = mount(|| {
        let presses = signal(0);
        let shown = link("Terms").on_press(move || presses.update(|count| *count += 1));
        (presses, column(shown))
    });
    let link = screen.get_by_role(Role::Link, "Terms");
    link.click();
    assert_eq!(presses.get_untracked(), 1);
    link.press_key(Key::Enter);
    assert_eq!(presses.get_untracked(), 2);
    link.press_key(Key::Space);
    assert_eq!(presses.get_untracked(), 2);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn an_external_link_says_in_its_name_that_it_leaves_the_app() {
    let (screen, ()) = mount(|| {
        let shown = column((
            link("Status").external(true).on_press(|| {}),
            link("Shop")
                .external(true)
                .external_label("(browser)")
                .on_press(|| {}),
            link("Not pressable"),
        ));
        ((), shown)
    });
    screen.get_by_role(Role::Link, "Status (opens outside the app)");
    screen.get_by_role(Role::Link, "Shop (browser)");
    assert!(
        screen.query_by_role(Role::Link, "Not pressable").is_none(),
        "text without a press is no link"
    );
}

#[test]
fn links_in_a_paragraph_lie_over_their_words_on_every_line() {
    let (screen, opened) = mount(|| {
        let opened = signal(Vec::<&'static str>::new());
        let open = move |name| move || opened.update(|names| names.push(name));
        let shown = column(
            link_text((
                "You agree to the ",
                link_span("Terms of Service of the whole company", open("terms")),
                " and the ",
                link_span("Privacy Policy", open("policy")),
                ".",
            ))
            .test_id("paragraph")
            .style(style().width(220).font_size(14)),
        );
        (opened, shown)
    });
    screen.run_until_idle();
    let paragraph = screen
        .get_by_test_id("paragraph")
        .rect()
        .expect("the paragraph is laid out");
    assert!(paragraph.height > 40.0, "the text wraps: {paragraph:?}");
    let terms = screen.get_by_role(Role::Link, "Terms of Service of the whole company");
    let first = terms.rect().expect("the link is laid out");
    assert!(first.width > 0.0 && first.height > 0.0, "{first:?}");
    assert!(first.x > paragraph.x, "it starts after the words before it");
    terms.click();
    assert_eq!(opened.get_untracked(), ["terms"]);
    // The start of the next line belongs to the same link.
    screen.click_at(paragraph.x + 4.0, first.bottom() + first.height / 2.0);
    assert_eq!(opened.get_untracked(), ["terms", "terms"]);
    let policy = screen.get_by_role(Role::Link, "Privacy Policy");
    policy.press_key(Key::Enter);
    assert_eq!(opened.get_untracked(), ["terms", "terms", "policy"]);
    // The words before the first link are plain text.
    screen.click_at(paragraph.x + 4.0, paragraph.y + 4.0);
    assert_eq!(opened.get_untracked().len(), 3);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn tab_reaches_each_link_of_a_paragraph_in_reading_order() {
    let (screen, ()) = mount(|| {
        let shown = link_text((
            link_span("One", || {}),
            ", ",
            link_span("two", || {}),
            " or three",
        ));
        ((), column(shown))
    });
    for name in ["One", "two"] {
        screen.press_key(Key::Tab);
        assert!(screen.get_by_role(Role::Link, name).is_focused(), "{name}");
    }
}
