//! Role: Behaviour of the display components in the Basic theme.

use kivact::interaction::{ToasterApi, use_toaster};
use kivact::prelude::*;
use kivact::test::{RenderOptions, Screen, render_with, render_with_handle};
use kivact::ui::{
    avatar, avatar_group, card, item_row, table, table_body, table_cell, table_head, table_header,
    table_row,
};
use kivact_ui_basic::{self as basic, ItemSize};
use std::time::Duration;

fn options() -> RenderOptions {
    RenderOptions::with_theme(basic::theme(ThemeMode::Light))
}

fn screen<V: IntoView>(view: impl FnOnce() -> V + 'static) -> Screen {
    render_with(options().reduced_motion(), view)
}

/// The width and the height of the node with the test id.
fn size(screen: &Screen, id: &str) -> (f64, f64) {
    let rect = screen.get_by_test_id(id).rect().expect("laid out");
    (rect.width, rect.height)
}

/// The left edge of the text.
fn left(screen: &Screen, text: &str) -> f64 {
    screen.get_by_text(text).rect().expect("laid out").x
}

fn settle(screen: &Screen) {
    screen.advance(Duration::from_millis(700));
}

/// Three toasts that stay, in the corner.
fn three_toasts() -> (Screen, ToasterApi) {
    let (screen, toaster) = render_with_handle(options(), || {
        let toaster = use_toaster();
        for title in ["First", "Second", "Third"] {
            toaster.push(Toast::new(title).duration(Some(Duration::from_secs(4))));
        }
        (
            toaster,
            column(toast_region(toaster)).style(style().size(pct(100), pct(100))),
        )
    });
    settle(&screen);
    (screen, toaster)
}

#[test]
fn a_closed_toast_stack_opens_under_the_pointer_and_holds_every_toast() {
    let (screen, _) = three_toasts();
    let top = |title: &str| {
        let card = screen.get_by_role(Role::Status, title);
        card.rect().expect("laid out").y
    };
    // Closed, each older toast looks out 12 px above the one before it.
    assert!((top("Third") - top("Second") - 12.0).abs() <= 1.0);
    assert!((top("Second") - top("First") - 12.0).abs() <= 1.0);
    let front = screen.get_by_role(Role::Status, "Third").rect().unwrap();
    screen.mouse_move(front.x + 40.0, front.y + 10.0);
    settle(&screen);
    // Open, the cards do not overlap.
    assert!(top("Third") - top("Second") >= front.height + 11.0);
    screen.advance(Duration::from_secs(20));
    screen.get_by_role(Role::Status, "First");
    screen.mouse_move(1.0, 1.0);
    screen.advance(Duration::from_secs(6));
    assert!(screen.query_by_role(Role::Status, "Third").is_none());
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn the_columns_of_a_table_fit_their_widest_cell_and_fill_the_table() {
    let screen = screen(|| {
        table((
            table_header(table_row((
                table_head("Id").width(100.0),
                table_head("Name"),
                table_head("Role"),
            ))),
            table_body(table_row((
                table_cell("1"),
                table_cell("A rather long name"),
                table_cell("User"),
            ))),
        ))
        .caption("People")
        .test_id("table")
        .style(style().width(500))
    });
    assert_eq!(left(&screen, "Name"), left(&screen, "A rather long name"));
    assert_eq!(left(&screen, "Name") - left(&screen, "Id"), 100.0);
    let name = left(&screen, "Role") - left(&screen, "Name");
    assert!(
        name > 200.0,
        "the long column takes the larger share: {name}"
    );
    screen.get_by_role(Role::Table, "People");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_wide_table_scrolls_instead_of_squeezing_its_cells() {
    let screen = screen(|| {
        table(table_body(table_row((
            table_cell("The first cell of this row"),
            table_cell("The second cell of this row"),
        ))))
        .test_id("table")
        .style(style().width(120))
    });
    assert_eq!(size(&screen, "table").0, 120.0);
    let gap =
        left(&screen, "The second cell of this row") - left(&screen, "The first cell of this row");
    assert!(gap > 120.0, "{gap}");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn the_size_of_an_avatar_group_is_the_size_of_its_avatars() {
    let screen = screen(|| {
        column((
            avatar_group((
                avatar("Ada").initials("A").test_id("large"),
                avatar("Bob").initials("B"),
                avatar("Cy").initials("C"),
            ))
            .max(2)
            .size(ControlSize::Large),
            avatar_group(avatar("Dee").initials("D").test_id("small")).size(ControlSize::Small),
        ))
    });
    assert_eq!(size(&screen, "large"), (40.0, 40.0));
    assert_eq!(size(&screen, "small"), (24.0, 24.0));
    screen.get_by_role(Role::Image, "1 more");
}

#[test]
fn a_flush_card_gives_its_content_the_whole_width() {
    let screen = screen(|| {
        let content = |id: &'static str| node().test_id(id).style(style().height(10));
        column((
            card(content("inset")).style(style().width(200)),
            card(content("flush")).flush(true).style(style().width(200)),
        ))
    });
    assert_eq!(size(&screen, "flush").0 - size(&screen, "inset").0, 32.0);
}

#[test]
fn an_extra_small_item_is_lower_than_a_small_one() {
    let screen = screen(|| {
        column((
            item_row("Small").variant(ItemSize::Sm).test_id("small"),
            item_row("Extra small").variant(ItemSize::Xs).test_id("xs"),
        ))
    });
    let height = |id| size(&screen, id).1;
    assert!(height("small") > height("xs"));
}

#[test]
fn a_card_header_can_put_its_description_over_a_large_title() {
    let screen = screen(|| {
        let figure = text("$1,250").style(style().font_size(30).line_height(1.2));
        column(
            card("Content").header(
                basic::card_header(figure)
                    .description("Revenue")
                    .description_first(true)
                    .action(text("+12%")),
            ),
        )
        .style(style().width(300))
    });
    let place = |label: &str| screen.get_by_text(label).rect().expect("laid out");
    let (title, description) = (place("$1,250"), place("Revenue"));
    assert_eq!(title.height, 36.0);
    let between = title.y - (description.y + description.height);
    assert!((between - 4.0).abs() <= 1.0, "{between}");
    assert_eq!(place("+12%").y, description.y, "the action is at the top");
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn a_centered_card_header_centers_its_title_and_description() {
    let screen = screen(|| {
        let header = basic::card_header("Welcome back")
            .description_content(text("Login with your account"))
            .align(Align::Center);
        column(card("Content").header(header).test_id("card")).style(style().width(300))
    });
    let middle = |rect: Rect| rect.x + rect.width / 2.0;
    let card = screen.get_by_test_id("card").rect().expect("laid out");
    for label in ["Welcome back", "Login with your account"] {
        let label = screen.get_by_text(label).rect().expect("laid out");
        assert!((middle(label) - middle(card)).abs() <= 1.0);
    }
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}

#[test]
fn every_icon_name_of_the_kit_draws_an_icon() {
    for name in ["check", "search", "settings", "trash-2"] {
        assert!(basic::ICON_NAMES.contains(&name), "{name}");
    }
    assert!(basic::ICON_NAMES.is_sorted(), "in alphabetical order");
    // An unknown name is reported, so no error means that all are known.
    let screen = screen(|| {
        let icons = basic::ICON_NAMES.iter().map(|name| icon(*name));
        row(icons.collect::<Vec<_>>()).style(style().flex_wrap(true))
    });
    assert!(screen.errors().is_empty(), "{:?}", screen.errors());
}
