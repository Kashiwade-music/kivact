//! The catalog pages of the blocks: one page per family.

use super::{
    dashboard, login, sidebar_01, sidebar_02, sidebar_03, sidebar_04, sidebar_05, sidebar_06,
    sidebar_07, sidebar_08, sidebar_09, sidebar_10, sidebar_11, sidebar_12, sidebar_13, sidebar_14,
    sidebar_15, sidebar_16, signup,
};
use catalog_shell::{Example, Page, PreviewAlign};

/// The login blocks.
pub(crate) fn logins() -> Page {
    Page::new("login-blocks", "Login blocks", "Blocks", include_str!("login.rs"))
        .description("Whole pages built from the kit's fields, cards and buttons. The parts several of them share are functions in examples/kivact-ui-basic/src/docs/blocks.")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "login-01",
            "Card",
            "A form in a card.",
            login::login_01,
        ).bleed())
        .example(Example::new(
            "login-02",
            "Beside a picture",
            "The form fills one half of the window, a picture the other.",
            login::login_02,
        ).bleed())
        .example(Example::new(
            "login-03",
            "On a muted page",
            "The services come first; the terms stand under the card.",
            login::login_03,
        ).bleed())
        .example(Example::new(
            "login-04",
            "Card with a picture",
            "A wide card holds the form and a picture.",
            login::login_04,
        ).bleed())
        .example(Example::new(
            "login-05",
            "E-mail only",
            "One field, then the services.",
            login::login_05,
        ).bleed())
}

/// The sign-up blocks.
pub(crate) fn signups() -> Page {
    Page::new("signup-blocks", "Sign-up blocks", "Blocks", include_str!("signup.rs"))
        .description("Whole pages built from the kit's fields, cards and buttons. The parts several of them share are functions in examples/kivact-ui-basic/src/docs/blocks.")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "signup-01",
            "Card",
            "A form in a card. Each field says what it needs.",
            signup::signup_01,
        ).bleed())
        .example(Example::new(
            "signup-02",
            "Beside a picture",
            "The form fills one half of the window, a picture the other.",
            signup::signup_02,
        ).bleed())
        .example(Example::new(
            "signup-03",
            "On a muted page",
            "The password and its confirmation share a row.",
            signup::signup_03,
        ).bleed())
        .example(Example::new(
            "signup-04",
            "Card with a picture",
            "A wide card holds the form and a picture.",
            signup::signup_04,
        ).bleed())
        .example(Example::new(
            "signup-05",
            "E-mail only",
            "One field, then the services.",
            signup::signup_05,
        ).bleed())
}

/// The dashboard.
pub(crate) fn dashboards() -> Page {
    Page::new("dashboard-blocks", "Dashboard block", "Blocks", include_str!("dashboard.rs"))
        .description("An application's first page: a sidebar, cards of numbers, a chart whose range can be chosen, and a table whose rows can be moved, selected and opened in a drawer. The sidebar and the table are files of their own in examples/kivact-ui-basic/src/docs/blocks.")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "dashboard-01",
            "Dashboard",
            "A dashboard with a sidebar, a chart and a data table.",
            dashboard::block,
        ).bleed())
}

/// The sidebar blocks.
pub(crate) fn sidebars() -> Page {
    let source = concat!(
        include_str!("sidebar_01.rs"),
        include_str!("sidebar_02.rs"),
        include_str!("sidebar_03.rs"),
        include_str!("sidebar_04.rs"),
        include_str!("sidebar_05.rs"),
        include_str!("sidebar_06.rs"),
        include_str!("sidebar_07.rs"),
        include_str!("sidebar_08.rs"),
        include_str!("sidebar_09.rs"),
        include_str!("sidebar_10.rs"),
        include_str!("sidebar_11.rs"),
        include_str!("sidebar_12.rs"),
        include_str!("sidebar_13.rs"),
        include_str!("sidebar_14.rs"),
        include_str!("sidebar_15.rs"),
        include_str!("sidebar_16.rs"),
    );
    let page = Page::new("sidebar-blocks", "Sidebar blocks", "Blocks", source)
        .description("Application layouts around a sidebar. The rows several blocks share are functions in examples/kivact-ui-basic/src/docs/blocks.")
        .align(PreviewAlign::Fill);
    applications(documentation(page))
}

/// The first half: mostly documentation around its table of contents.
fn documentation(page: Page) -> Page {
    page
        .example(Example::new(
            "sidebar-01",
            "Grouped",
            "A sidebar with the documentation grouped by section. A menu chooses the version.",
            sidebar_01::block,
        ).bleed())
        .example(Example::new(
            "sidebar-02",
            "Collapsible sections",
            "Each group opens and closes with its label.",
            sidebar_02::block,
        ).bleed())
        .example(Example::new(
            "sidebar-03",
            "Submenus",
            "The pages stand in lists under the rows of their sections.",
            sidebar_03::block,
        ).bleed())
        .example(Example::new(
            "sidebar-04",
            "Floating with submenus",
            "The sidebar is a card. A recipe of the sidebar's theme moves the lists and takes their rule away.",
            sidebar_04::block,
        ).bleed())
        .example(Example::new(
            "sidebar-05",
            "Collapsible submenus",
            "A press on a row opens its list; the end of the row says which way.",
            sidebar_05::block,
        ).bleed())
        .example(Example::new(
            "sidebar-06",
            "Submenus as menus",
            "Each row opens a menu beside the sidebar. A card stands in the footer.",
            sidebar_06::block,
        ).bleed())
        .example(Example::new(
            "sidebar-07",
            "Collapses to icons",
            "Closing the sidebar leaves a column of icons with tooltips.",
            sidebar_07::block,
        ).bleed())
        .example(Example::new(
            "sidebar-08",
            "Inset with secondary navigation",
            "The page is a card, and a second menu stands at the foot of the sidebar.",
            sidebar_08::block,
        ).bleed())
}

/// The second half: applications.
fn applications(page: Page) -> Page {
    page.example(
        Example::new(
            "sidebar-09",
            "Nested sidebars",
            "A sidebar can hold others: a column of icons, and the list it chooses.",
            sidebar_09::block,
        )
        .bleed(),
    )
    .example(
        Example::new(
            "sidebar-10",
            "Sidebar in a popover",
            "The page's actions are a sidebar's menu in a popover.",
            sidebar_10::block,
        )
        .bleed(),
    )
    .example(
        Example::new(
            "sidebar-11",
            "File tree",
            "Rows inside the lists of rows make a tree.",
            sidebar_11::block,
        )
        .bleed(),
    )
    .example(
        Example::new(
            "sidebar-12",
            "Calendar",
            "A month and groups of calendars that can be shown and hidden.",
            sidebar_12::block,
        )
        .bleed(),
    )
    .example(
        Example::new(
            "sidebar-13",
            "Sidebar in a dialog",
            "Without a provider a sidebar is a plain column, here in a dialog.",
            sidebar_13::block,
        )
        .bleed(),
    )
    .example(
        Example::new(
            "sidebar-14",
            "On the right",
            "A table of contents after the page.",
            sidebar_14::block,
        )
        .bleed(),
    )
    .example(
        Example::new(
            "sidebar-15",
            "Left and right",
            "A sidebar that opens and closes, and a column that stays beside the page.",
            sidebar_15::block,
        )
        .bleed(),
    )
    .example(
        Example::new(
            "sidebar-16",
            "Under a site header",
            "The provider's header spans the sidebar and the page.",
            sidebar_16::block,
        )
        .bleed(),
    )
}
