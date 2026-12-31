//! Role: Verify avatars, alerts, key caps, empty states, tables and toasts.
use kivact::interaction::{Tone, use_toaster};
use kivact::prelude::*;
use kivact::ui::{
    alert, avatar, avatar_group, empty_state, kbd_key, table, table_body, table_cell, table_head,
    table_header, table_row,
};
use kivact_public_api_tests::support::mount;
use std::time::Duration;

#[test]
fn an_avatar_group_sizes_its_avatars_and_names_the_rest() {
    let (screen, size) = mount(|| {
        let size = signal(ControlSize::Small);
        (
            size,
            avatar_group((
                avatar("Ada").initials("A").test_id("ada"),
                avatar("Bob").initials("B"),
                avatar("Cy").initials("C"),
            ))
            .max(1)
            .size(size),
        )
    });
    let width = || screen.get_by_test_id("ada").rect().expect("laid out").width;
    let small = width();
    size.set(ControlSize::Large);
    screen.run_until_idle();
    assert!(width() > small);
    screen.get_by_role(Role::Image, "2 more");
    assert!(screen.query_by_text("B").is_none());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn an_alert_without_a_title_is_named_by_its_description() {
    let (screen, ()) = mount(|| ((), alert("").description("The disk is almost full.")));
    let named = |role| screen.query_by_role(role, "The disk is almost full.");
    assert!(named(Role::Status).or(named(Role::Alert)).is_some());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_key_cap_shows_its_text_or_only_its_icon() {
    let (screen, ()) = mount(|| {
        (
            (),
            row((
                kbd_key("Ctrl"),
                kbd_key("Command").icon(icon("x")).hide_label(true),
            )),
        )
    });
    screen.get_by_text("Ctrl");
    assert!(screen.query_by_text("Command").is_none());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn an_empty_state_takes_views_for_its_picture_and_description() {
    let (screen, ()) = mount(|| {
        (
            (),
            empty_state("No projects")
                .media(text("Picture"))
                .description_content(text("Create the first one.")),
        )
    });
    for text in ["No projects", "Picture", "Create the first one."] {
        screen.get_by_text(text);
    }
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_cell_over_two_columns_moves_the_next_one_and_columns_follow_their_content() {
    let (screen, name) = mount(|| {
        let name = signal("Ada".to_owned());
        (
            name,
            table((
                table_header(table_row((
                    table_head("Name"),
                    table_head("Role"),
                    table_head("Age"),
                ))),
                table_body((
                    table_row((
                        table_cell(text(name)),
                        table_cell("Admin"),
                        table_cell("36"),
                    )),
                    table_row((table_cell("Mean").col_span(2usize), table_cell("40"))),
                )),
            ))
            .style(style().width(400)),
        )
    });
    let left = |text: &str| screen.get_by_text(text).rect().expect("laid out").x;
    assert_eq!(left("Age"), left("36"));
    assert_eq!(left("Age"), left("40"));
    let before = left("Role");
    name.set("Ada, Countess of Lovelace".to_owned());
    screen.run_until_idle();
    assert!(left("Role") > before);
    assert_eq!(left("Role"), left("Admin"));
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_loading_toast_stays_until_an_update_and_then_takes_its_time() {
    let (screen, toaster) = mount(|| {
        let toaster = use_toaster();
        (toaster, toast_region(toaster))
    });
    let id = toaster.push(Toast::loading("Saving"));
    screen.advance(Duration::from_secs(60));
    screen.get_by_role(Role::Status, "Saving");
    toaster.update(id, Toast::new("Saved").tone(Tone::Success));
    screen.run_until_idle();
    screen.get_by_role(Role::Status, "Saved");
    assert!(screen.query_by_text("Saving").is_none());
    screen.advance(Duration::from_secs(4));
    screen.get_by_role(Role::Status, "Saved");
    screen.advance(Duration::from_secs(2));
    assert!(screen.query_by_role(Role::Status, "Saved").is_none());
    // Nothing happens to a toast that is gone.
    toaster.update(id, Toast::new("Late"));
    screen.run_until_idle();
    assert!(screen.query_by_text("Late").is_none());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_toast_with_only_a_description_is_named_by_it() {
    let (screen, toaster) = mount(|| {
        let toaster = use_toaster();
        (toaster, toast_region(toaster))
    });
    toaster.push(Toast::new("").description("Event creation undone."));
    screen.run_until_idle();
    screen.get_by_role(Role::Status, "Event creation undone.");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
