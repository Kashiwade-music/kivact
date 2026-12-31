//! Catalog page of Table: caption, footer, and badges, menus, selects and fields in the cells.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::prelude::*;
use kivact::ui::{
    TableBody, TableHeader, table, table_body, table_cell, table_footer, table_head, table_header,
    table_row,
};
use kivact::view::{OverlayAlign, Placement};

pub(crate) fn page() -> Page {
    Page::new("table", "Table", "Components", include_str!("table.rs"))
        .description("A table that arranges data in rows and columns. The rows share the columns: each is as wide as its widest cell, and together they fill the table.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::{table, table_body, table_cell, table_head, table_header, table_row};")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "basic",
            "Basic",
            "width on a head fixes the width of its column. caption adds a text under the table, which also names it.",
            invoice_table,
        ))
        .example(Example::new(
            "footer",
            "With Footer",
            "table_footer shows a total. A cell with col_span covers several columns.",
            with_footer,
        ))
        .example(Example::new(
            "simple",
            "Simple",
            "align(TextAlign::End) moves the content of a cell to the end.",
            simple,
        ))
        .example(Example::new(
            "badges",
            "With Badges",
            "A cell holds any view, here a tinted text.",
            with_badges,
        ))
        .example(Example::new(
            "actions",
            "With Actions",
            "A menu in the last cell of each row.",
            with_actions,
        ))
        .example(Example::new(
            "select",
            "With Select",
            "A select in each row. A table wider than its room scrolls sideways.",
            with_select,
        ))
        .example(Example::new(
            "input",
            "With Input",
            "A text field in each row.",
            with_input,
        ))
        .example(Example::new(
            "selected",
            "Selected rows",
            "selected marks a row, here from the checkbox in its first cell.",
            selected_rows,
        ))
}

/// The head of the invoices.
fn invoice_header() -> TableHeader {
    table_header(table_row((
        table_head("Invoice").width(100.0),
        table_head("Status"),
        table_head("Method"),
        table_head("Amount").align(TextAlign::End),
    )))
}

/// A row for each of the first three invoices.
fn invoice_rows() -> TableBody {
    let invoices = [
        ("INV001", "Paid", "Credit Card", "$250.00"),
        ("INV002", "Pending", "PayPal", "$150.00"),
        ("INV003", "Unpaid", "Bank Transfer", "$350.00"),
    ];
    table_body(invoices.map(|(invoice, status, method, amount)| {
        table_row((
            table_cell(invoice).style(style().font_weight(500)),
            table_cell(status),
            table_cell(method),
            table_cell(amount).align(TextAlign::End),
        ))
    }))
}

// example: basic
fn invoice_table() -> impl IntoView {
    table((invoice_header(), invoice_rows())).caption("A list of your recent invoices.")
}
// end example

// example: footer
fn with_footer() -> impl IntoView {
    let total = table_row((
        table_cell("Total").col_span(3usize),
        table_cell("$2,500.00").align(TextAlign::End),
    ));
    table((invoice_header(), invoice_rows(), table_footer(total)))
        .caption("A list of your recent invoices.")
}
// end example

// example: simple
fn simple() -> impl IntoView {
    let people = [
        ("Sarah Chen", "sarah.chen@acme.com", "Admin"),
        ("Marc Rodriguez", "marcus.rodriguez@acme.com", "User"),
        ("Emily Watson", "emily.watson@acme.com", "User"),
    ];
    table((
        table_header(table_row((
            table_head("Name"),
            table_head("Email"),
            table_head("Role").align(TextAlign::End),
        ))),
        table_body(people.map(|(name, email, role)| {
            table_row((
                table_cell(name).style(style().font_weight(500)),
                table_cell(email),
                table_cell(role).align(TextAlign::End),
            ))
        })),
    ))
}
// end example

// example: badges
/// The text and the fill of a tint, in the light and in the dark theme.
#[derive(Clone, Copy)]
struct Tint {
    light: u32,
    dark: u32,
    fill: u32,
}

const GREEN: Tint = Tint {
    light: 0x008236,
    dark: 0x05df72,
    fill: 0x00c950,
};
const BLUE: Tint = Tint {
    light: 0x1447e6,
    dark: 0x51a2ff,
    fill: 0x2b7fff,
};
const YELLOW: Tint = Tint {
    light: 0xa65f00,
    dark: 0xfdc700,
    fill: 0xf0b100,
};
const GRAY: Tint = Tint {
    light: 0x364153,
    dark: 0x99a1af,
    fill: 0x6a7282,
};

fn pill(label: &'static str, tint: Tint) -> impl IntoView {
    row(text(label)).style(move || {
        let is_dark = use_theme().get().mode() == ThemeMode::Dark;
        style()
            .padding_x(8)
            .padding_y(4)
            .border_radius(999)
            .font_weight(500)
            .background(rgb(tint.fill).with_alpha(0.1))
            .color(rgb(if is_dark { tint.dark } else { tint.light }))
    })
}

fn with_badges() -> impl IntoView {
    let tasks = [
        ("Design homepage", ("Completed", GREEN), ("High", BLUE)),
        ("Implement API", ("In Progress", YELLOW), ("Medium", GRAY)),
        ("Write tests", ("Pending", GRAY), ("Low", GRAY)),
    ];
    table((
        table_header(table_row((
            table_head("Task"),
            table_head("Status"),
            table_head("Priority").align(TextAlign::End),
        ))),
        table_body(tasks.map(|(task, status, priority)| {
            table_row((
                table_cell(task).style(style().font_weight(500)),
                table_cell(pill(status.0, status.1)),
                table_cell(pill(priority.0, priority.1)).align(TextAlign::End),
            ))
        })),
    ))
}
// end example

// example: actions
fn with_actions() -> impl IntoView {
    let products = [
        ("Wireless Mouse", "$29.99"),
        ("Mechanical Keyboard", "$129.99"),
        ("USB-C Hub", "$49.99"),
    ];
    let actions = || {
        let entries = vec![
            MenuEntry::item("edit", "Edit"),
            MenuEntry::item("duplicate", "Duplicate"),
            MenuEntry::separator(),
            MenuEntry::item("delete", "Delete").destructive(true),
        ];
        menu("Actions", entries)
            .placement(Placement::Below.align(OverlayAlign::End))
            .attach(
                button("Open menu")
                    .icon(icon("ellipsis"))
                    .hide_label(true)
                    .variant(ButtonVariant::Ghost),
            )
    };
    table((
        table_header(table_row((
            table_head("Product"),
            table_head("Price"),
            table_head("Actions").align(TextAlign::End),
        ))),
        table_body(products.map(|(product, price)| {
            table_row((
                table_cell(product).style(style().font_weight(500)),
                table_cell(price),
                table_cell(actions()).align(TextAlign::End),
            ))
        })),
    ))
}
// end example

// example: select
fn with_select() -> impl IntoView {
    let people = || {
        vec![
            ListItem::new("sarah", "Sarah Chen"),
            ListItem::new("marcus", "Marc Rodriguez"),
            ListItem::new("emily", "Emily Watson"),
            ListItem::new("david", "David Kim"),
        ]
    };
    let tasks = [
        ("Design homepage", "sarah", "In Progress"),
        ("Implement API", "marcus", "Pending"),
        ("Write tests", "emily", "Not Started"),
    ];
    table((
        table_header(table_row((
            table_head("Task"),
            table_head("Assignee"),
            table_head("Status"),
        ))),
        table_body(tasks.map(|(task, assignee, status)| {
            let assignee = select(people(), signal(Some(assignee)))
                .label("Assignee")
                .size(ControlSize::Small)
                .style(style().width(160));
            table_row((
                table_cell(task).style(style().font_weight(500)),
                table_cell(assignee),
                table_cell(status),
            ))
        })),
    ))
}
// end example

// example: input
fn with_input() -> impl IntoView {
    let products = [
        ("Wireless Mouse", "1", "$29.99"),
        ("Mechanical Keyboard", "2", "$129.99"),
        ("USB-C Hub", "1", "$49.99"),
    ];
    table((
        table_header(table_row((
            table_head("Product"),
            table_head("Quantity"),
            table_head("Price"),
        ))),
        table_body(products.map(|(product, quantity, price)| {
            let quantity = text_input(signal(quantity.to_string()))
                .label("Quantity")
                .style(style().width(80));
            table_row((
                table_cell(product).style(style().font_weight(500)),
                table_cell(quantity),
                table_cell(price),
            ))
        })),
    ))
}
// end example

// example: selected
fn selected_rows() -> impl IntoView {
    let row = |name: &'static str, role: &'static str, is_chosen: bool| {
        let chosen = signal(is_chosen);
        table_row((
            table_cell(checkbox(name, chosen).hide_label(true)).width(32.0),
            table_cell(name),
            table_cell(role).align(TextAlign::End),
        ))
        .selected(chosen)
    };
    table(table_body((
        row("Sarah Chen", "Admin", true),
        row("Marc Rodriguez", "User", false),
        row("Emily Watson", "User", false),
    )))
}
// end example
