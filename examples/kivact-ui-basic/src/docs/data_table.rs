//! Catalog page of Data Table: rows that are sorted, filtered, selected and paged.

use catalog_shell::{Example, Page, PreviewAlign};
use kivact::i18n::{FractionDigits, Grouping, NumberStyle};
use kivact::interaction::SortOrder;
use kivact::prelude::*;
use kivact::ui::{DataColumn, data_table};
use kivact_ui_basic as basic;

pub(crate) fn page() -> Page {
    Page::new("data-table", "Data Table", "Components", include_str!("data_table.rs"))
        .description("The standard kivact::ui::data_table in the Lyra look. The rows can be of any type; a key identifies each one. Sorting, filtering, selection and paging appear when the app passes the state for them, so the app can read and set it at any time.")
        .usage("use kivact::prelude::*;\nuse kivact::ui::{DataColumn, data_table};\nuse kivact_ui_basic as basic;")
        .align(PreviewAlign::Fill)
        .example(Example::new(
            "payments",
            "Data Table",
            "Everything together: a filter field and a Columns menu in the toolbar, check boxes, sorted columns, a menu on each row and pages.",
            payments_table,
        ).wide())
        .example(Example::new(
            "basic",
            "Basic Table",
            "A column has a title and the text of a row's cell. cell(..) draws a cell another way, and numeric(true) puts it at the end.",
            basic_table,
        ).wide())
        .example(Example::new(
            "actions",
            "Row Actions",
            "row_actions adds a last column. Here it is a menu for the row.",
            row_actions,
        ).wide())
        .example(Example::new(
            "pagination",
            "Pagination",
            "page(page, 5) shows five rows and the buttons that turn the page. page_sizes lets the reader choose how many.",
            pagination,
        ).wide())
        .example(Example::new(
            "sorting",
            "Sorting",
            "A column with compare(..) or sortable() sorts when its header is pressed. sort(..) is optional: with it the table starts sorted.",
            sorting,
        ).wide())
        .example(Example::new(
            "filtering",
            "Filtering",
            "filter(query) shows a field over the table. A row stays when the filter of one of its columns matches.",
            filtering,
        ).wide())
        .example(Example::new(
            "visibility",
            "Visibility",
            "visible(..) shows or hides a column. The toolbar is the place for a menu of the columns.",
            visibility,
        ).wide())
        .example(Example::new(
            "selection",
            "Row Selection",
            "selection(keys) adds a check box to each row and one for the page. The app reads the chosen keys from the same signal.",
            selection,
        ).wide())
}

// example: payments
fn payments_table() -> impl IntoView {
    let columns = Columns::new();
    let page = signal(0);
    data_table(payments(), |payment: &Payment| payment.id, columns.list())
        .row_label(|payment: &Payment| payment.email.to_owned())
        .filter(signal(String::new()))
        .selection(signal(Vec::new()))
        .page(page, 5)
        .toolbar(move |table| {
            let search = table.filter.map(|query| {
                text_input(query)
                    .label("Filter emails")
                    .placeholder("Filter emails...")
                    .style(style().max_width(384).flex_grow(1))
            });
            row((search, columns.menu())).style(
                style()
                    .width(pct(100))
                    .padding_y(16)
                    .gap(8)
                    .justify_content(Justify::SpaceBetween),
            )
        })
        .row_actions(48.0, payment_menu)
}
// end example

// example: basic
fn basic_table() -> impl IntoView {
    data_table(
        payments(),
        |payment: &Payment| payment.id,
        vec![
            DataColumn::new("Status", |payment: &Payment| payment.status.to_owned()),
            DataColumn::new("Email", |payment: &Payment| payment.email.to_owned()),
            DataColumn::new("Amount", |payment: &Payment| dollars(payment.amount))
                .numeric(true)
                .cell(|payment: &Payment| {
                    text(dollars(payment.amount)).style(style().font_weight(500))
                }),
        ],
    )
}
// end example

// example: actions
fn row_actions() -> impl IntoView {
    data_table(
        payments(),
        |payment: &Payment| payment.id,
        vec![
            DataColumn::new("Status", |payment: &Payment| payment.status.to_owned()),
            DataColumn::new("Email", |payment: &Payment| payment.email.to_owned()),
        ],
    )
    .row_actions(48.0, payment_menu)
}

/// The menu of one payment.
fn payment_menu(payment: Value<Payment>) -> impl IntoView {
    #[derive(Clone, PartialEq, Eq, Hash)]
    enum Action {
        CopyId,
        ViewCustomer,
        ViewDetails,
    }
    let entries = vec![
        MenuEntry::heading("Actions"),
        MenuEntry::item(Action::CopyId, "Copy payment ID"),
        MenuEntry::separator(),
        MenuEntry::item(Action::ViewCustomer, "View customer"),
        MenuEntry::item(Action::ViewDetails, "View payment details"),
    ];
    let toaster = kivact::interaction::use_toaster();
    menu("Actions", entries)
        .on_activate(move |action: Action| {
            let payment = payment.get_untracked();
            let told = match action {
                Action::CopyId => format!("Payment {}", payment.id),
                Action::ViewCustomer => payment.email.to_owned(),
                Action::ViewDetails => dollars(payment.amount),
            };
            toaster.push(kivact::interaction::Toast::new(told));
        })
        .attach(
            button("Open menu")
                .hide_label(true)
                .icon(icon("ellipsis"))
                .variant(ButtonVariant::Ghost),
        )
}
// end example

// example: pagination
fn pagination() -> impl IntoView {
    let size = signal(5);
    data_table(
        payments(),
        |payment: &Payment| payment.id,
        vec![
            DataColumn::new("Email", |payment: &Payment| payment.email.to_owned()),
            DataColumn::new("Amount", |payment: &Payment| dollars(payment.amount)).numeric(true),
        ],
    )
    .page(signal(0), size)
    .page_sizes(size, vec![5, 10])
}
// end example

// example: sorting
fn sorting() -> impl IntoView {
    let by_amount = signal(Some((1, SortOrder::Descending)));
    data_table(
        payments(),
        |payment: &Payment| payment.id,
        vec![
            DataColumn::new("Email", |payment: &Payment| payment.email.to_owned()).sortable(),
            DataColumn::new("Amount", |payment: &Payment| dollars(payment.amount))
                .compare(|a, b| a.amount.total_cmp(&b.amount))
                .numeric(true),
        ],
    )
    .sort(by_amount)
}
// end example

// example: filtering
fn filtering() -> impl IntoView {
    data_table(
        payments(),
        |payment: &Payment| payment.id,
        vec![
            DataColumn::new("Email", |payment: &Payment| payment.email.to_owned())
                .filter(|payment, query| payment.email.contains(&query.to_lowercase())),
            DataColumn::new("Status", |payment: &Payment| payment.status.to_owned())
                .filter(|payment, query| payment.status.contains(&query.to_lowercase())),
        ],
    )
    .filter(signal("example".to_owned()))
}
// end example

// example: visibility
fn visibility() -> impl IntoView {
    let columns = Columns::new();
    data_table(payments(), |payment: &Payment| payment.id, columns.list()).toolbar(move |_| {
        row(columns.menu()).style(
            style()
                .width(pct(100))
                .padding_y(16)
                .justify_content(Justify::End),
        )
    })
}

/// Which of the three columns of the payments are shown.
#[derive(Clone, Copy)]
struct Columns {
    shown: Signal<[bool; 3]>,
}

impl Columns {
    fn new() -> Self {
        Self {
            shown: signal([true; 3]),
        }
    }

    fn list(self) -> Vec<DataColumn<Payment>> {
        let is_shown = move |index: usize| move || self.shown.with(|shown| shown[index]);
        vec![
            DataColumn::new("Status", |payment: &Payment| payment.status.to_owned())
                .visible(is_shown(0)),
            DataColumn::new("Email", |payment: &Payment| payment.email.to_owned())
                .sortable()
                .filter(|payment, query| payment.email.contains(&query.to_lowercase()))
                .visible(is_shown(1)),
            DataColumn::new("Amount", |payment: &Payment| dollars(payment.amount))
                .numeric(true)
                .cell(|payment: &Payment| {
                    text(dollars(payment.amount)).style(style().font_weight(500))
                })
                .visible(is_shown(2)),
        ]
    }

    /// A button that opens a menu with a check for each column.
    fn menu(self) -> impl IntoView {
        let entries = memo(move || {
            let shown = self.shown.get();
            ["Status", "Email", "Amount"]
                .into_iter()
                .zip(shown)
                .enumerate()
                .map(|(index, (title, is_shown))| {
                    MenuEntry::checkbox(index, title, is_shown).keep_open(true)
                })
                .collect::<Vec<_>>()
        });
        menu("Columns", entries)
            .on_activate(move |index: usize| {
                self.shown.update(|shown| shown[index] = !shown[index]);
            })
            .attach(
                button("Columns")
                    .variant(ButtonVariant::Outline)
                    .end(icon("chevron-down")),
            )
    }
}
// end example

// example: selection
fn selection() -> impl IntoView {
    let chosen = signal(vec![2_u32]);
    let amount = move || {
        let total: f64 = payments()
            .iter()
            .filter(|payment| chosen.with(|keys| keys.contains(&payment.id)))
            .map(|payment| payment.amount)
            .sum();
        format!("Total of the selection: {}", dollars(total))
    };
    column((
        data_table(
            payments(),
            |payment: &Payment| payment.id,
            vec![
                DataColumn::new("Email", |payment: &Payment| payment.email.to_owned()),
                DataColumn::new("Amount", |payment: &Payment| dollars(payment.amount))
                    .numeric(true),
            ],
        )
        .selection(chosen),
        basic::muted(amount),
    ))
    .style(style().width(pct(100)))
}
// end example

#[derive(Clone, PartialEq)]
struct Payment {
    id: u32,
    amount: f64,
    status: &'static str,
    email: &'static str,
}

fn payments() -> Vec<Payment> {
    let payment = |id, amount, status, email| Payment {
        id,
        amount,
        status,
        email,
    };
    vec![
        payment(1, 316.0, "Success", "ken99@example.com"),
        payment(2, 242.0, "Success", "abe45@example.com"),
        payment(3, 837.0, "Processing", "monserrat44@example.com"),
        payment(4, 874.0, "Success", "silas22@example.com"),
        payment(5, 721.0, "Failed", "carmella@example.com"),
        payment(6, 99.0, "Pending", "dora71@example.com"),
        payment(7, 1204.5, "Success", "zed@example.com"),
    ]
}

/// "$1,204.50".
fn dollars(amount: f64) -> String {
    let cents = NumberStyle {
        fraction_digits: FractionDigits::Range { min: 2, max: 2 },
        grouping: Grouping::Locale,
    };
    let number = kivact::i18n::use_locale()
        .get()
        .format_number(amount, cents);
    format!("${number}")
}
