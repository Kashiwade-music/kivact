//! Role: Verify core pagination, stepper, breadcrumb and exclusive navigation behavior.
use kivact::interaction::{NavEntry, use_navigation_menu};
use kivact::prelude::*;
use kivact::ui::PaginationMode;
use kivact::ui::{
    NavigationItem, StepperItem, breadcrumb, navigation_menu, pagination, split, split_pane,
    splitter, stepper,
};
use kivact::view::CurrentItem;
use kivact::view::Modifiers;
use kivact_public_api_tests::support::mount;
use std::time::Duration;

#[test]
fn pagination_moves_pages_and_keeps_focus() {
    let (screen, page) = mount(|| {
        let page = signal(0usize);
        (page, pagination(20usize, page))
    });
    let next = screen.get_by_role(Role::Button, "Next page");
    next.click();
    assert_eq!(page.get_untracked(), 1);
    assert!(next.is_focused());
    next.press_key(Key::Enter);
    assert_eq!(page.get_untracked(), 2);
    screen.get_by_role(Role::Button, "4").click();
    assert_eq!(page.get_untracked(), 3);
    assert_eq!(
        screen.get_by_role(Role::Button, "4").current_item(),
        Some(CurrentItem::Page)
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn stepper_marks_the_current_step() {
    let (screen, (current, width)) = mount(|| {
        let current = signal(1usize);
        let width = signal(600.0);
        (
            (current, width),
            stepper(
                vec![
                    StepperItem::new("Account"),
                    StepperItem::new("Address").description("Delivery address"),
                    StepperItem::new("Confirm"),
                ],
                current,
            )
            .style(move || style().width(width.get())),
        )
    });
    assert_eq!(
        screen.get_by_role(Role::ListItem, "Address").current_item(),
        Some(CurrentItem::Step)
    );
    current.set(2);
    screen.run_until_idle();
    assert_eq!(
        screen.get_by_role(Role::ListItem, "Address").current_item(),
        None
    );
    assert_eq!(
        screen.get_by_role(Role::ListItem, "Confirm").current_item(),
        Some(CurrentItem::Step)
    );
    width.set(180.0);
    screen.run_until_idle();
    assert!(screen.query_by_role(Role::ListItem, "Account").is_none());
    assert!(screen.get_by_role(Role::ListItem, "Confirm").is_visible());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn breadcrumb_marks_the_current_page() {
    let (screen, activated) = mount(|| {
        let activated = signal(None);
        (
            activated,
            breadcrumb(vec![
                ListItem::new(0, "Home"),
                ListItem::new(1, "Guide"),
                ListItem::new(2, "Navigation"),
            ])
            .on_activate(move |key| activated.set(Some(key))),
        )
    });
    assert_eq!(
        screen.get_by_role(Role::Text, "Navigation").current_item(),
        Some(CurrentItem::Page)
    );
    screen.get_by_role(Role::Link, "Guide").click();
    assert_eq!(activated.get_untracked(), Some(1));
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn navigation_menu_opens_on_hover_and_pins_on_click() {
    let (screen, ()) = mount(|| {
        (
            (),
            column((
                navigation_menu(
                    "Main",
                    [
                        NavigationItem::panel("Docs", || button("Read guide")),
                        NavigationItem::panel("About", || text("About content")),
                    ],
                ),
                button("Outside"),
            )),
        )
    });
    let docs = screen.get_by_role(Role::Button, "Docs");
    docs.hover();
    assert!(screen.get_by_role(Role::Button, "Read guide").is_visible());
    docs.click();
    screen.get_by_role(Role::Button, "Outside").hover();
    screen.advance(Duration::from_millis(200));
    assert!(screen.get_by_role(Role::Button, "Read guide").is_visible());
    docs.press_key(Key::Escape);
    assert!(screen.query_by_role(Role::Button, "Read guide").is_none());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_navigation_menu_marks_the_page_the_user_is_on() {
    let (screen, page) = mount(|| {
        let page = signal("home");
        (
            page,
            navigation_menu(
                "Main",
                [
                    NavigationItem::link("Home", move || page.set("home"))
                        .current(move || page.get() == "home"),
                    NavigationItem::panel("Docs", move || {
                        kivact::ui::navigation_menu_link("Guide")
                            .current(move || page.get() == "guide")
                            .on_press(move || page.set("guide"))
                    })
                    .current(move || page.get() == "guide"),
                ],
            ),
        )
    });
    let home = screen.get_by_role(Role::Link, "Home");
    let docs = screen.get_by_role(Role::Button, "Docs");
    assert_eq!(home.current_item(), Some(CurrentItem::Page));
    assert_eq!(docs.current_item(), None);
    docs.click();
    screen.get_by_role(Role::Link, "Guide").click();
    assert_eq!(page.get_untracked(), "guide");
    assert_eq!(home.current_item(), None);
    assert_eq!(docs.current_item(), Some(CurrentItem::True));
    docs.click();
    assert_eq!(
        screen.get_by_role(Role::Link, "Guide").current_item(),
        Some(CurrentItem::Page)
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_disabled_navigation_entry_opens_nothing_while_the_others_work() {
    let (screen, ()) = mount(|| {
        (
            (),
            navigation_menu(
                "Main",
                [
                    NavigationItem::panel("Docs", || text("Docs content")).disabled(true),
                    NavigationItem::panel("About", || text("About content")),
                ],
            ),
        )
    });
    let docs = screen.get_by_role(Role::Button, "Docs");
    assert!(docs.is_disabled());
    let at = docs.rect().expect("laid out").center();
    screen.click_at(at.x, at.y);
    assert!(screen.query_by_text("Docs content").is_none());
    screen.get_by_role(Role::Button, "About").click();
    assert!(screen.query_by_text("About content").is_some());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_navigation_panel_knows_from_which_side_it_replaced_another_one() {
    let (screen, (entry, menu, panels)) = mount(|| {
        let menu = use_navigation_menu(signal(false));
        ((menu.entry(), menu, [menu.panel(), menu.panel()]), node())
    });
    panels[1].show();
    screen.run_until_idle();
    assert_eq!(entry.get_untracked(), NavEntry::Opened);
    panels[0].show();
    screen.run_until_idle();
    assert_eq!(entry.get_untracked(), NavEntry::Backward);
    panels[1].show();
    screen.run_until_idle();
    assert_eq!(entry.get_untracked(), NavEntry::Forward);
    menu.hide();
    panels[0].show();
    screen.run_until_idle();
    assert_eq!(entry.get_untracked(), NavEntry::Opened);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn pagination_input_commits_and_clamps_the_one_based_draft() {
    let (screen, page) = mount(|| {
        let page = signal(0usize);
        (page, pagination(4usize, page).mode(PaginationMode::Input))
    });
    let field = screen.get_by_role(Role::TextBox, "Page");
    field.press_key_with(
        Key::Char('a'),
        Modifiers {
            ctrl: true,
            ..Modifiers::default()
        },
    );
    field.type_text("99");
    field.press_key(Key::Enter);
    assert_eq!(page.get_untracked(), 3);
    assert_eq!(field.value().as_deref(), Some("4"));
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn navigation_actions_and_rich_panel_links_share_the_existing_close_owner() {
    let (screen, clicks) = mount(|| {
        let clicks = signal(0usize);
        (
            clicks,
            navigation_menu(
                "Site",
                [
                    NavigationItem::panel("Resources", move || {
                        kivact::ui::navigation_menu_link("Guide")
                            .description("Read the guide")
                            .icon(icon("chevron-right"))
                            .on_press(move || clicks.update(|n| *n += 1))
                    }),
                    NavigationItem::link("Home", move || clicks.update(|n| *n += 10)),
                ],
            ),
        )
    });
    screen.get_by_role(Role::Button, "Resources").click();
    screen.get_by_role(Role::Link, "Guide").click();
    assert_eq!(clicks.get_untracked(), 1);
    assert!(screen.query_by_role(Role::Link, "Guide").is_none());
    screen.get_by_role(Role::Link, "Home").press_key(Key::Enter);
    assert_eq!(clicks.get_untracked(), 11);
    assert!(screen.query_by_role(Role::Link, "Guide").is_none());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_navigation_link_runs_the_callers_press_and_closes_its_panel() {
    let (screen, count) = mount(|| {
        let count = signal(0usize);
        (
            count,
            navigation_menu(
                "Site",
                [NavigationItem::panel("Docs", move || {
                    kivact::ui::navigation_menu_link("Guide")
                        .on_press(move || count.update(|n| *n += 1))
                })],
            ),
        )
    });
    screen.get_by_role(Role::Button, "Docs").click();
    screen.get_by_role(Role::Link, "Guide").click();
    assert_eq!(count.get_untracked(), 1);
    assert!(screen.query_by_role(Role::Link, "Guide").is_none());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn pagination_shows_the_arrows_and_the_numbers_it_is_asked_for() {
    let (screen, page) = mount(|| {
        let page = signal(0usize);
        (
            page,
            column((
                pagination(3usize, page).arrows(false).name("Numbers"),
                pagination(3usize, page)
                    .mode(PaginationMode::Arrows)
                    .name("Arrows"),
                pagination(3usize, page).has_more(true).name("Open end"),
            )),
        )
    });
    let numbers = screen.within(screen.get_by_role(Role::Navigation, "Numbers"));
    assert!(
        numbers
            .query_by_role(Role::Button, "Previous page")
            .is_none()
    );
    assert!(numbers.query_by_role(Role::Button, "Next page").is_none());
    numbers.get_by_role(Role::Button, "3").click();
    assert_eq!(page.get_untracked(), 2);
    let arrows = screen.within(screen.get_by_role(Role::Navigation, "Arrows"));
    assert!(arrows.query_by_role(Role::Button, "2").is_none());
    assert!(arrows.get_by_role(Role::Button, "Next page").is_disabled());
    arrows.get_by_role(Role::Button, "Previous page").click();
    assert_eq!(page.get_untracked(), 1);
    let open_end = screen.within(screen.get_by_role(Role::Navigation, "Open end"));
    page.set(2);
    screen.run_until_idle();
    assert!(
        !open_end
            .get_by_role(Role::Button, "Next page")
            .is_disabled(),
        "the last known page is not the last page"
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_disabled_breadcrumb_item_is_not_a_link() {
    let (screen, chosen) = mount(|| {
        let chosen = signal(None);
        (
            chosen,
            breadcrumb([
                ListItem::new("home", "Home"),
                ListItem::new("hidden", "Hidden").disabled(true),
                ListItem::new("page", "Page"),
            ])
            .on_activate(move |key| chosen.set(Some(key))),
        )
    });
    assert!(screen.query_by_role(Role::Link, "Hidden").is_none());
    assert!(screen.get_by_text("Hidden").is_visible());
    screen.get_by_role(Role::Link, "Home").click();
    assert_eq!(chosen.get_untracked(), Some("home"));
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn tabs_share_the_width_and_keep_a_view_at_their_end() {
    let (screen, shown) = mount(|| {
        let shown = signal("a");
        let items = || [ListItem::new("a", "A"), ListItem::new("b", "A longer one")];
        (
            shown,
            column((
                tabs("Stretched", items(), shown)
                    .stretch(true)
                    .style(style().width(300)),
                tabs("Ended", items(), shown)
                    .end(button("Add"))
                    .content(|key| text(format!("Panel {key}")))
                    .style(style().width(300)),
            )),
        )
    });
    let list = screen.get_by_role(Role::TabList, "Stretched");
    let width = |name: &str| list.get_by_role(Role::Tab, name).rect().unwrap().width;
    assert!((width("A") - width("A longer one")).abs() <= 1.0);
    assert!(width("A") > 130.0, "{}", width("A"));
    let add = screen.get_by_role(Role::Button, "Add").rect().unwrap();
    assert!((add.x + add.width - 300.0).abs() <= 1.0, "{add:?}");
    let ended = screen.within(screen.get_by_role(Role::TabList, "Ended"));
    assert!(
        ended.query_by_role(Role::Button, "Add").is_none(),
        "the end view is beside the tab list"
    );
    ended.get_by_role(Role::Tab, "A longer one").click();
    assert_eq!(shown.get_untracked(), "b");
    assert!(screen.get_by_text("Panel b").is_visible());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_split_keeps_the_least_share_of_each_pane() {
    let (screen, sizes) = mount(|| {
        let sizes = signal(vec![0.5, 0.5]);
        (
            sizes,
            split(
                sizes,
                (
                    split_pane(text("One")).min_size(0.2),
                    split_pane(text("Two")).min_size(0.3),
                ),
            )
            .style(style().size(400, 100)),
        )
    });
    screen.get_by_role(Role::Splitter, "Resize").focus();
    screen.press_key(Key::Home);
    assert!((sizes.get_untracked()[0] - 0.2).abs() < 1e-6);
    screen.press_key(Key::End);
    assert!((sizes.get_untracked()[1] - 0.3).abs() < 1e-6);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_split_starts_at_the_default_sizes_and_keeps_the_greatest_one() {
    let (screen, sizes) = mount(|| {
        let sizes = signal(Vec::new());
        (
            sizes,
            split(
                sizes,
                (
                    split_pane(text("Files")).default_size(0.25).max_size(0.4),
                    text("Editor"),
                    text("Preview"),
                ),
            )
            .style(style().size(400, 100)),
        )
    });
    let handles = screen.all_by_role(Role::Splitter, "Resize");
    assert_eq!(handles.len(), 2);
    handles[0].focus();
    screen.press_key(Key::End);
    let now = sizes.get_untracked();
    assert!((now[0] - 0.4).abs() < 1e-6, "{now:?}");
    assert!((now[2] - 0.375).abs() < 1e-6, "{now:?}");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn enter_collapses_a_collapsible_pane_on_either_side_and_opens_it_again() {
    let (screen, sizes) = mount(|| {
        let sizes = signal(vec![0.7, 0.3]);
        (
            sizes,
            split(
                sizes,
                (
                    text("Editor"),
                    split_pane(button("Details"))
                        .min_size(0.2)
                        .collapsible(true),
                ),
            )
            .style(style().size(400, 100)),
        )
    });
    screen.get_by_role(Role::Splitter, "Resize").focus();
    screen.press_key(Key::Enter);
    assert_eq!(sizes.get_untracked()[1], 0.0);
    screen.press_key(Key::Enter);
    assert!((sizes.get_untracked()[1] - 0.3).abs() < 1e-6);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_splitter_collapses_a_pane_that_is_dragged_far_below_its_least_size() {
    let (screen, size) = mount(|| {
        let size = signal(200.0);
        let range = kivact::interaction::ScalarRange::new(120.0, 300.0).expect("a valid range");
        (
            size,
            splitter("Sidebar width", size, range)
                .collapsible(true)
                .collapsed_size(40)
                .style(style().size(500, 100)),
        )
    });
    let handle = screen.get_by_role(Role::Splitter, "Sidebar width");
    let at = handle.rect().expect("laid out");
    let (x, y) = (at.x + at.width / 2.0, at.y + at.height / 2.0);
    screen.mouse_move(x, y);
    screen.mouse_down(kivact::view::MouseButton::Primary);
    screen.mouse_move(x - 100.0, y);
    assert_eq!(size.get_untracked(), 120.0, "it stops at the least size");
    screen.mouse_move(x - 150.0, y);
    assert_eq!(size.get_untracked(), 40.0, "it collapses from half way");
    screen.mouse_up(kivact::view::MouseButton::Primary);
    handle.focus();
    screen.press_key(Key::Enter);
    assert_eq!(size.get_untracked(), 200.0, "it opens where it was");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
