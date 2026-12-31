//! Role: Verify each required APG accordion keyboard and expansion difference.
// Source: https://www.w3.org/WAI/ARIA/apg/patterns/accordion/
use kivact::prelude::*;
use kivact_public_api_tests::support::mount;

#[test]
fn accordion_enter_and_space_toggle_panels_and_publish_expanded() {
    let (screen, ()) = mount(|| {
        (
            (),
            kivact::ui::disclosure_group(
                [
                    kivact::ui::DisclosureItem::new(1, "First", || button("Inside")),
                    kivact::ui::DisclosureItem::new(2, "Second", || text("Second body")),
                ],
                signal(Vec::<u8>::new()),
            ),
        )
    });
    let first = screen.get_by_role(Role::Button, "First");
    first.focus();
    screen.press_key(Key::Enter);
    assert_eq!(first.is_expanded(), Some(true));
    screen.press_key(Key::Space);
    assert_eq!(first.is_expanded(), Some(false));
    screen.press_key(Key::Space);
    screen.get_by_role(Role::Button, "Second").click();
    assert_eq!(
        first.is_expanded(),
        Some(true),
        "multiple selection preserves another expanded panel"
    );
    assert_eq!(
        screen.get_by_role(Role::Button, "Second").is_expanded(),
        Some(true)
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn accordion_tab_sequence_includes_headers_and_expanded_panel_controls() {
    let (screen, ()) = mount(|| {
        (
            (),
            kivact::ui::disclosure_group(
                [
                    kivact::ui::DisclosureItem::new(1, "First", || button("Inside")),
                    kivact::ui::DisclosureItem::new(2, "Second", || text("Second body")),
                ],
                signal(Some(1)),
            ),
        )
    });
    screen.get_by_role(Role::Button, "First").focus();
    screen.press_tab(false);
    assert!(screen.get_by_role(Role::Button, "Inside").is_focused());
    screen.press_tab(false);
    assert!(screen.get_by_role(Role::Button, "Second").is_focused());
    screen.press_tab(true);
    assert!(screen.get_by_role(Role::Button, "Inside").is_focused());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn accordion_always_open_header_exposes_disabled_and_expanded() {
    let (screen, open) = mount(|| {
        let open = signal(false);
        (
            open,
            kivact::ui::disclosure("Permanent", open, || text("Permanent body")).always_open(true),
        )
    });
    let header = screen.get_by_role(Role::Button, "Permanent");
    assert_eq!(header.is_expanded(), Some(true));
    assert!(
        header.is_disabled(),
        "a header that cannot collapse exposes disabled semantics"
    );
    assert!(
        !open.get_untracked(),
        "the structural option does not overwrite the caller binding"
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
