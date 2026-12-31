//! Role: Verify the sidebar's widths, trigger, shortcut and rail.
//! Also its resize handle and its sub lists.

use kivact::prelude::*;
use kivact::test::Screen;
use kivact::ui::{
    SidebarChevron, SidebarCollapsible, SidebarResize, SidebarSide, SidebarVariant, sidebar,
    sidebar_action, sidebar_group, sidebar_menu, sidebar_menu_button, sidebar_menu_sub_button,
    sidebar_provider, sidebar_trigger, use_sidebar,
};
use kivact::view::Modifiers;

fn app_sidebar() -> impl IntoView {
    sidebar()
        .rail(true)
        .test_id("sidebar")
        .header(text("Acme Inc"))
        .content(sidebar_group("Application").content(sidebar_menu(vec![
                sidebar_menu_button("Home")
                    .icon(kivact::view::icon("check"))
                    .active(true)
                    .test_id("home")
                    .into_view(),
                sidebar_menu_button("Inbox")
                    .icon(kivact::view::icon("copy"))
                    .badge("12")
                    .test_id("inbox")
                    .into_view(),
                sidebar_menu_button("Settings")
                    .icon(kivact::view::icon("calendar"))
                    .sub(column((
                        sidebar_menu_sub_button("Profile").active(true),
                        sidebar_menu_sub_button("Billing"),
                    )))
                    .test_id("settings")
                    .into_view(),
            ])))
        .footer(sidebar_menu_button("Account").icon(kivact::view::icon("dot")))
}

fn mount_sidebar() -> (Screen, Signal<bool>) {
    kivact::test::render_with_handle(
        kivact::test::RenderOptions::with_theme(Theme::light())
            .window_size(900.0, 700.0)
            .reduced_motion(),
        move || {
            let open = signal(true);
            (
                open,
                column(
                    sidebar_provider(
                        open,
                        app_sidebar,
                        column((sidebar_trigger().test_id("trigger"), text("Page content")))
                            .style(style().padding(8).gap(8))
                            .into_view(),
                    )
                    .collapsible(SidebarCollapsible::Icon)
                    .variant(SidebarVariant::Sidebar)
                    .side(SidebarSide::Left)
                    .test_id("provider"),
                )
                .style(style().width(800).height(500)),
            )
        },
    )
}

fn width_of(screen: &Screen, id: &str) -> f64 {
    screen.get_by_test_id(id).rect().expect("laid out").width
}

#[test]
fn sidebar_toggles_by_trigger_shortcut_and_rail_between_256_and_48() {
    let (screen, open) = mount_sidebar();
    assert_eq!(width_of(&screen, "sidebar"), 256.0);
    assert_eq!(
        screen.all_by_role(Role::Button, "Toggle Sidebar").len(),
        2,
        "the trigger and the rail"
    );
    let trigger = screen.get_by_test_id("trigger");
    trigger.click();
    assert!(!open.get_untracked());
    assert_eq!(width_of(&screen, "sidebar"), 48.0);
    // The page took the freed room.
    let page = screen.get_by_text("Page content").rect().expect("laid out");
    assert!(page.x < 100.0, "{page:?}");
    trigger.click();
    assert!(open.get_untracked());
    assert_eq!(width_of(&screen, "sidebar"), 256.0);

    // Ctrl+B toggles while the focus is inside the provider.
    trigger.focus();
    let ctrl = Modifiers {
        ctrl: true,
        ..Default::default()
    };
    trigger.press_key_with(Key::Char('b'), ctrl);
    assert!(!open.get_untracked());
    assert_eq!(width_of(&screen, "sidebar"), 48.0);
    trigger.press_key_with(Key::Char('b'), ctrl);
    assert!(open.get_untracked());
    // Plain B does nothing.
    trigger.press_key(Key::Char('b'));
    assert!(open.get_untracked());

    // The rail toggles too; it is not a tab stop.
    let rail = screen
        .all_by_role(Role::Button, "Toggle Sidebar")
        .into_iter()
        .find(|e| e.rect().is_some_and(|r| r.width == 16.0))
        .expect("the rail is 16 px wide");
    rail.click();
    assert!(!open.get_untracked());
    rail.click();
    assert!(open.get_untracked());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
    screen.assert_layout();
}

fn mount_resizable(width: f64) -> (Screen, Signal<f64>) {
    kivact::test::render_with_handle(
        kivact::test::RenderOptions::with_theme(Theme::light())
            .window_size(900.0, 700.0)
            .reduced_motion(),
        move || {
            let width = signal(width);
            (
                width,
                column(
                    sidebar_provider(
                        signal(true),
                        || sidebar().header(text("Acme Inc")).test_id("sidebar"),
                        column(text("Page content")).into_view(),
                    )
                    .resize(SidebarResize {
                        width,
                        min: 200.0,
                        max: 400.0,
                    })
                    .test_id("provider"),
                )
                .style(style().width(800).height(500)),
            )
        },
    )
}

#[test]
fn a_resizable_sidebar_follows_its_width_between_min_and_max() {
    let (screen, width) = mount_resizable(300.0);
    assert_eq!(width_of(&screen, "sidebar"), 300.0);
    // The handle is a splitter; the arrow keys move it 8 px.
    let split = screen.get_by_role(Role::Splitter, "Resize sidebar");
    split.focus();
    split.press_key(Key::ArrowRight);
    screen.run_until_idle();
    assert_eq!(width.get_untracked(), 308.0);
    assert_eq!(width_of(&screen, "sidebar"), 308.0);
    // A width outside the bounds is kept between them.
    width.set(1000.0);
    screen.run_until_idle();
    assert_eq!(width_of(&screen, "sidebar"), 400.0);
    width.set(10.0);
    screen.run_until_idle();
    assert_eq!(width_of(&screen, "sidebar"), 200.0);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
    screen.assert_layout();
}

/// A page part that shows the sidebar state it reads with `use_sidebar`.
#[component]
fn sidebar_probe() -> impl Element {
    let icon_only = use_sidebar().map(|sidebar| sidebar.is_icon_only());
    text(move || match icon_only {
        Some(icon_only) if icon_only.get() => "probe icon".to_string(),
        Some(_) => "probe full".to_string(),
        None => "probe none".to_string(),
    })
}

fn mount_probe() -> (Screen, Signal<bool>) {
    kivact::test::render_with_handle(
        kivact::test::RenderOptions::with_theme(Theme::light())
            .window_size(900.0, 700.0)
            .reduced_motion(),
        move || {
            let open = signal(true);
            (
                open,
                column(
                    sidebar_provider(open, app_sidebar, sidebar_probe().into_view())
                        .collapsible(SidebarCollapsible::Icon)
                        .test_id("provider"),
                )
                .style(style().width(800).height(500)),
            )
        },
    )
}

#[test]
fn use_sidebar_reads_the_providers_icon_only_state() {
    let (screen, _) = mount_probe();
    screen.get_by_text("probe full");
    let rail = screen
        .all_by_role(Role::Button, "Toggle Sidebar")
        .into_iter()
        .find(|e| e.rect().is_some_and(|r| r.width == 16.0))
        .expect("the rail is 16 px wide");
    rail.click();
    screen.run_until_idle();
    screen.get_by_text("probe icon");
    rail.click();
    screen.run_until_idle();
    screen.get_by_text("probe full");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

fn mount_sub_menu() -> (Screen, Signal<bool>) {
    kivact::test::render_with_handle(
        kivact::test::RenderOptions::with_theme(Theme::light())
            .window_size(900.0, 700.0)
            .reduced_motion(),
        move || {
            let sub_open = signal(false);
            let menu = move || {
                sidebar_menu(vec![
                    sidebar_menu_button("Settings")
                        .icon(kivact::view::icon("calendar"))
                        .open(sub_open)
                        .sub(column((
                            sidebar_menu_sub_button("Profile"),
                            sidebar_menu_sub_button("Billing"),
                        )))
                        .into_view(),
                ])
            };
            (
                sub_open,
                column(
                    sidebar_provider(
                        signal(true),
                        move || sidebar().content(sidebar_group("Application").content(menu())),
                        column(text("Page content")).into_view(),
                    )
                    .test_id("provider"),
                )
                .style(style().width(800).height(500)),
            )
        },
    )
}

#[test]
fn a_menu_button_with_sub_open_toggles_its_sub_items() {
    let (screen, sub_open) = mount_sub_menu();
    assert_eq!(
        screen.get_by_role(Role::Button, "Settings").is_expanded(),
        Some(false)
    );
    assert!(screen.query_by_role(Role::Link, "Profile").is_none());
    screen.get_by_role(Role::Button, "Settings").click();
    screen.run_until_idle();
    assert!(sub_open.get_untracked());
    assert_eq!(
        screen.get_by_role(Role::Button, "Settings").is_expanded(),
        Some(true)
    );
    assert!(screen.query_by_role(Role::Link, "Profile").is_some());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
    screen.assert_layout();
}

#[test]
fn a_disabled_menu_button_takes_no_press() {
    let (screen, hits) = kivact::test::render_with_handle(
        kivact::test::RenderOptions::with_theme(Theme::light())
            .window_size(900.0, 700.0)
            .reduced_motion(),
        move || {
            let hits = signal(0_u32);
            let menu = move || {
                sidebar_menu(vec![
                    sidebar_menu_button("Locked")
                        .icon(kivact::view::icon("calendar"))
                        .disabled(true)
                        .on_press(move || hits.update(|hits| *hits += 1))
                        .into_view(),
                    sidebar_menu_button("Open")
                        .icon(kivact::view::icon("copy"))
                        .on_press(move || hits.update(|hits| *hits += 1))
                        .into_view(),
                ])
            };
            (
                hits,
                column(
                    sidebar_provider(
                        signal(true),
                        move || sidebar().content(sidebar_group("Application").content(menu())),
                        column(text("Page content")).into_view(),
                    )
                    .test_id("provider"),
                )
                .style(style().width(800).height(500)),
            )
        },
    );
    let locked = screen.get_by_role(Role::Button, "Locked");
    assert!(locked.is_disabled());
    // A disabled row takes no press even where the pointer lands on it.
    locked.force_click();
    assert_eq!(hits.get_untracked(), 0);
    // The enabled row next to it does.
    screen.get_by_role(Role::Button, "Open").click();
    assert_eq!(hits.get_untracked(), 1);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
    screen.assert_layout();
}

/// A window `width` px wide whose root is a provider around `navigation`.
fn mount_page<V: IntoView>(
    width: f64,
    collapsible: SidebarCollapsible,
    navigation: impl Fn() -> V + 'static,
) -> (Screen, Signal<bool>) {
    kivact::test::render_with_handle(
        kivact::test::RenderOptions::with_theme(Theme::light())
            .window_size(width, 500.0)
            .reduced_motion(),
        move || {
            let open = signal(true);
            let page = column((sidebar_trigger().test_id("trigger"), text("Page content")));
            (
                open,
                sidebar_provider(open, navigation, page.style(style().flex_grow(1)))
                    .collapsible(collapsible),
            )
        },
    )
}

#[test]
fn a_narrow_window_shows_the_sidebar_in_a_sheet() {
    let (screen, open) = mount_page(500.0, SidebarCollapsible::Offcanvas, app_sidebar);
    assert!(
        screen.query_by_role(Role::Button, "Home").is_none(),
        "the sheet starts closed, whatever the docked sidebar's state is"
    );
    screen.get_by_test_id("trigger").click();
    screen.run_until_idle();
    let home = screen.get_by_role(Role::Button, "Home");
    assert!(home.rect().expect("laid out").right() <= 288.0);
    assert!(open.get_untracked(), "the docked state is left alone");
    home.press_key(Key::Escape);
    screen.run_until_idle();
    assert!(screen.query_by_role(Role::Button, "Home").is_none());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_closed_offcanvas_sidebar_gives_its_room_to_the_page_and_takes_no_focus() {
    let (screen, open) = mount_page(900.0, SidebarCollapsible::Offcanvas, app_sidebar);
    let left = || {
        let page = screen.get_by_text("Page content").rect();
        page.expect("laid out").x
    };
    assert_eq!(left(), 256.0);
    open.set(false);
    screen.run_until_idle();
    assert_eq!(left(), 0.0);
    assert!(
        screen.query_by_role(Role::Button, "Home").is_none(),
        "a sidebar out of view is not in the accessibility tree"
    );
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_group_with_open_shows_its_rows_only_while_open() {
    let (screen, _) = mount_page(900.0, SidebarCollapsible::Offcanvas, || {
        sidebar().content(
            sidebar_group("Help")
                .open(signal(false))
                .content(sidebar_menu(sidebar_menu_button("Support"))),
        )
    });
    let label = screen.get_by_role(Role::Button, "Help");
    assert_eq!(label.is_expanded(), Some(false));
    assert!(screen.query_by_role(Role::Button, "Support").is_none());
    label.click();
    screen.run_until_idle();
    assert_eq!(label.is_expanded(), Some(true));
    screen.get_by_role(Role::Button, "Support");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

/// A sidebar with one row: it opens a page, its action opens a menu.
fn project_sidebar(pressed: Signal<Vec<&'static str>>) -> impl IntoView {
    let log = move |what| move || pressed.update(|pressed| pressed.push(what));
    let actions = menu("Project actions", vec![MenuEntry::item("delete", "Delete")])
        .on_activate(move |_: &'static str| log("delete")());
    sidebar().content(sidebar_menu(
        sidebar_menu_button("Travel")
            .on_press(log("row"))
            .action(sidebar_action("More").menu(actions)),
    ))
}

#[test]
fn an_action_beside_a_row_opens_its_menu_without_pressing_the_row() {
    let ((screen, _), pressed) = {
        let pressed = std::rc::Rc::new(std::cell::Cell::new(None));
        let handle = pressed.clone();
        let mounted = mount_page(900.0, SidebarCollapsible::Offcanvas, move || {
            let log = signal(Vec::new());
            handle.set(Some(log));
            project_sidebar(log)
        });
        (mounted, pressed.get().expect("the sidebar is mounted"))
    };
    screen.get_by_role(Role::Button, "More").click();
    screen.run_until_idle();
    assert!(pressed.with_untracked(Vec::is_empty), "the row was pressed");
    screen.get_by_role(Role::MenuItem, "Delete").click();
    screen.run_until_idle();
    screen.get_by_role(Role::Button, "Travel").click();
    assert_eq!(pressed.get_untracked(), ["delete", "row"]);
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn an_action_chevron_opens_the_sub_list_and_leaves_the_press_to_the_row() {
    let (screen, _) = mount_page(900.0, SidebarCollapsible::Offcanvas, || {
        let count = signal(0_u32);
        sidebar().content(sidebar_menu((
            sidebar_menu_button("Models")
                .chevron(SidebarChevron::Action)
                .open(signal(false))
                .sub(sidebar_menu_sub_button("Genesis"))
                .on_press(move || count.update(|count| *count += 1)),
            text(move || format!("pressed {}", count.get())),
        )))
    });
    screen.get_by_role(Role::Button, "Models").click();
    screen.run_until_idle();
    screen.get_by_text("pressed 1");
    assert!(screen.query_by_role(Role::Link, "Genesis").is_none());
    let toggle = screen.get_by_role(Role::Button, "Toggle Models");
    toggle.click();
    screen.run_until_idle();
    screen.get_by_text("pressed 1");
    screen.get_by_role(Role::Link, "Genesis");
    assert_eq!(toggle.is_expanded(), Some(true));
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_sidebar_inside_the_sidebar_keeps_its_own_width() {
    let (screen, open) = mount_page(900.0, SidebarCollapsible::Icon, || {
        sidebar().test_id("outer").content(row((
            sidebar()
                .icon_only(true)
                .test_id("icons")
                .content(sidebar_menu(
                    sidebar_menu_button("Inbox").icon(kivact::view::icon("copy")),
                ))
                .style(style().width(48)),
            sidebar()
                .test_id("list")
                .content(text("Messages"))
                .style(style().flex_grow(1).flex_basis(0)),
        )))
    });
    assert_eq!(width_of(&screen, "outer"), 256.0);
    assert_eq!(width_of(&screen, "icons"), 48.0);
    open.set(false);
    screen.run_until_idle();
    assert_eq!(width_of(&screen, "outer"), 48.0);
    assert_eq!(width_of(&screen, "icons"), 48.0);
    screen.get_by_role(Role::Button, "Inbox");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_closed_group_shows_its_rows_in_the_icon_column() {
    let (screen, open) = mount_page(900.0, SidebarCollapsible::Icon, || {
        sidebar().content(
            sidebar_group("Help")
                .open(signal(false))
                .content(sidebar_menu(
                    sidebar_menu_button("Support").icon(kivact::view::icon("check")),
                )),
        )
    });
    assert!(screen.query_by_role(Role::Button, "Support").is_none());
    open.set(false);
    screen.advance(std::time::Duration::from_secs(1));
    assert!(
        screen.query_by_role(Role::Button, "Help").is_none(),
        "nothing opens the group here"
    );
    screen.get_by_role(Role::Button, "Support");
    open.set(true);
    screen.advance(std::time::Duration::from_secs(1));
    assert!(screen.query_by_role(Role::Button, "Support").is_none());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_sheet_that_a_wide_window_took_away_stays_closed_in_the_next_narrow_one() {
    let (screen, open) = mount_page(500.0, SidebarCollapsible::Offcanvas, app_sidebar);
    let settle = || screen.advance(std::time::Duration::from_secs(1));
    let sheets = || screen.all_by_role(Role::Dialog, "Sidebar").len();
    screen.get_by_test_id("trigger").click();
    settle();
    assert_eq!(sheets(), 1);
    screen.resize(900.0, 500.0);
    settle();
    assert_eq!(sheets(), 0);
    screen.get_by_role(Role::Button, "Home");
    screen.resize(500.0, 500.0);
    settle();
    assert_eq!(sheets(), 0, "nobody asked for the sheet");
    assert!(screen.query_by_role(Role::Button, "Home").is_none());
    assert!(open.get_untracked(), "the docked state is left alone");
    screen.get_by_test_id("trigger").click();
    settle();
    assert_eq!(sheets(), 1, "the trigger still opens it");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn the_active_rows_of_a_sidebar_are_the_current_page() {
    use kivact::view::CurrentItem;
    let (screen, _) = mount_sidebar();
    let home = screen.get_by_role(Role::Button, "Home");
    assert_eq!(home.current_item(), Some(CurrentItem::Page));
    assert!(!home.is_selected());
    let profile = screen.get_by_role(Role::Link, "Profile");
    assert_eq!(profile.current_item(), Some(CurrentItem::Page));
    let billing = screen.get_by_role(Role::Link, "Billing");
    assert_ne!(billing.current_item(), Some(CurrentItem::Page));
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn each_sub_list_toggle_is_named_after_its_row() {
    let (screen, _) = mount_page(900.0, SidebarCollapsible::Offcanvas, || {
        let row = |label: &'static str| {
            sidebar_menu_button(label)
                .chevron(SidebarChevron::Action)
                .open(signal(false))
                .sub(sidebar_menu_sub_button("Genesis"))
                .on_press(|| {})
        };
        sidebar().content(sidebar_menu((row("Models"), row("Datasets"))))
    });
    screen.get_by_role(Role::Button, "Toggle Models");
    screen.get_by_role(Role::Button, "Toggle Datasets");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
