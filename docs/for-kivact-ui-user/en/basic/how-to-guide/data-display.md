# Display data: tables, charts, badges, avatars and code

[日本語](../../../jp/basic/how-to-guide/data-display.md)

This guide shows how to present information that the user reads rather than edits: a small static table, a sortable and filterable data table, a chart, status badges, avatars and a block of code. It assumes you have done the [tutorial](../getting-started/README.md).

The kit never owns your data. Collections come in as plain `Vec`s (or a signal of one, so the view follows changes), and what the user does (a copy request, a selection) comes back through a signal or a callback that you handle.

## Show a small static table

`kivact::ui::table` is for content that is laid out by hand. Build it from a header, a body and optionally a footer:

```rust,no_run
use kivact::prelude::*;
use kivact::ui::{
    table, table_body, table_cell, table_footer, table_head, table_header, table_row,
};

#[component]
fn invoices() -> impl Element {
    let invoice = |id: &'static str, status: &'static str, amount: &'static str| {
        table_row((
            table_cell(id),
            table_cell(status),
            table_cell(amount).align(TextAlign::End),
        ))
    };
    table((
        table_header(table_row((
            table_head("Invoice").width(110.0),
            table_head("Status"),
            table_head("Amount").align(TextAlign::End),
        ))),
        table_body((
            invoice("INV001", "Paid", "$250.00"),
            invoice("INV002", "Pending", "$150.00"),
        )),
        table_footer(table_row((
            table_cell("Total").col_span(2usize),
            table_cell("$400.00").align(TextAlign::End),
        ))),
    ))
    .caption("A list of recent invoices.")
    .style(style().width(460))
}
```

The rows share the columns: each is as wide as its widest cell, and together they fill the table. `.width(..)` on one cell, usually the head, fixes the width of its column. A table wider than its room scrolls sideways. `.caption(..)` is a text under the table that also names it. A row can be made selectable: `kivact::ui::table_row(..).selected(move || chosen.get() == index).on_press(move || chosen.set(index))`.

## Show many rows with sorting, filtering, selection and paging

For real data use the standard `kivact::ui::data_table(rows, key, columns)`. The theme draws it in the Lyra look. Each `DataColumn` has a title and a function that makes the cell text; optional modifiers add sorting (`.compare(..)`), filtering (`.filter(..)`) and right alignment (`.numeric(true)`):

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[derive(Clone, PartialEq)]
struct Payment {
    id: u32,
    email: &'static str,
    amount: f64,
}

#[component]
fn payments() -> impl Element {
    let data = vec![
        Payment {
            id: 1,
            email: "ken99@example.com",
            amount: 316.0,
        },
        Payment {
            id: 2,
            email: "abe45@example.com",
            amount: 242.0,
        },
        Payment {
            id: 3,
            email: "silas22@example.com",
            amount: 874.0,
        },
    ];
    let query = signal(String::new());
    let selected = signal(Vec::<u32>::new());
    let sort = signal(None);
    let page = signal(0_usize);
    let columns = vec![
        kivact::ui::DataColumn::new("Email", |p: &Payment| p.email.to_string())
            .compare(|a, b| a.email.cmp(b.email))
            .filter(|p: &Payment, q: &str| p.email.contains(q)),
        kivact::ui::DataColumn::new("Amount", |p: &Payment| format!("${:.2}", p.amount))
            .compare(|a, b| a.amount.total_cmp(&b.amount))
            .numeric(true),
    ];
    column((
        text_input(query).label("Filter emails").placeholder("Filter emails..."),
        kivact::ui::data_table(data, |p: &Payment| p.id, columns)
            .row_label(|p: &Payment| p.email.to_string())
            .filter(query)
            .selection(selected)
            .sort(sort)
            .page(page, 5),
        basic::muted(move || format!("{} selected", selected.get().len())),
    ))
    .style(style().width(560).gap(8))
}
```

- The row type needs `Clone + PartialEq`, because the table compares rows to update only what changed. The key function (here `p.id`) gives every row a stable identity for selection and focus. Selection holds keys, not row numbers.
- `selection`, `sort`, `filter` and `page` are all optional signals you own. The table writes them when the user clicks a header, a check box or a page button, and you can write them too (to clear the selection, say). `sort` holds `Option<(column index, direction)>`.
- `.row_label(..)` gives each row's accessible name, which is what a screen reader says for its check box.
- `.toolbar(|context| view)` replaces the area above the table, for a filter box together with a "Columns" menu as in shadcn's data table. `.row_actions(width, |row| view)` adds a trailing column of controls (a "..." menu per row). The catalog's Data Table page has both worked out.
- The table's own texts (`Filter...`, `No results found.`, `Page 1 of 3`, ...) come from messages under `data_table.*` that you can replace; see [Theme and tokens](theme-and-tokens.md#choose-the-fonts).

## Draw a chart

`basic::chart(series, rows)` draws bar, line, area, pie, radar and radial charts. A `ChartSeries` has the name of a series, and a `ChartRow` has a label and one value per series:

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn visitors() -> impl Element {
    let series = vec![
        basic::ChartSeries::new("Desktop"),
        basic::ChartSeries::new("Mobile"),
    ];
    let data = vec![
        basic::ChartRow::new("Jan", [186.0, 80.0]),
        basic::ChartRow::new("Feb", [305.0, 200.0]),
        basic::ChartRow::new("Mar", [237.0, 120.0]),
    ];
    kivact::ui::card(
        basic::chart(series, data)
            .kind(basic::ChartKind::Line)
            .legend(basic::ChartLegend::Bottom)
            .style(style().width(pct(100)).height(220)),
    )
    .header(basic::card_header("Visitors").description("January - March"))
    .style(style().width(560))
}
```

- `.kind(..)` is one of `Bar` (default), `Line`, `Area`, `Pie`, `Radar` and `Radial`. For a pie or radial chart, each series is a slice or ring sized by the sum of its values over all rows; `.inner_radius(..)` makes a pie a ring, and `.center(view)` fills its middle, for example with `basic::chart_total(1125.0).label("Visitors")`. A radar chart has one axis per row. `.stacked(true)` puts bars or areas on top of each other.
- Series use the theme's five chart colors in order, so a theme switch recolors them. Set `ChartSeries::new(..).color(rgb(0x2563eb))` to pin one, or `.color(Color::var(&MY_COLOR_VAR))` for a color variable of your own that each theme sets. `.icon("app-window")` shows an icon for the series in the legend and the tooltip, in place of the mark in its color.
- `.orientation(kivact::view::Orientation::Horizontal)` lays bars out sideways. `.curve(..)` shapes lines and areas, and `.dots(true)` marks their points. `.value_format(|v| format!("{v:.0}k"))` changes how values read in the axis and tooltips. By default a value follows the app's locale, with grouped thousands and at most three decimals (`1,234.5` in en-US, `1.234,5` in de-DE).
- The grid, the labels of the categories and the tooltip are shown unless you turn them off with `.grid(false)`, `.category_axis(false)` and `.tooltip(false)`. `.value_axis(true)` and `.legend(basic::ChartLegend::Bottom)` (or `Top`) add the other parts. Labels under the plot that would touch are left out, starting from the last one; `.label_gap(32)` keeps them further apart. `.fade_to(0.1)` on a series fades its area towards the axis. A chart is as wide as you make it and has the shape 16:9, unless its `.style(..)` gives a height.
- Pass a signal of rows (`signal(Vec<ChartRow>)`) as `data` to update the chart live.
- Hovering shows a tooltip with the values, and so do the arrow keys when the chart has the focus. `.indicator(..)` chooses its marks, `.tooltip_title_format(|label| ..)` writes its first line, and `.tooltip_row(|series, value| view.into_view())` builds the line of a series yourself. The chart also has an accessible summary, from the messages `basic.chart.*`.

## Mark status with badges and people with avatars

A badge is a small label. An avatar shows an image, or the fallback text when it has none:

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn people() -> impl Element {
    column((
        row((
            kivact::ui::badge("Active"),
            kivact::ui::badge("Draft").variant(basic::BadgeVariant::Secondary),
            kivact::ui::badge("Failed").variant(basic::BadgeVariant::Destructive),
            kivact::ui::badge("Verified")
                .variant(basic::BadgeVariant::Outline)
                .icon(icon("badge-check")),
        ))
        .style(style().gap(8).align_items(Align::Center)),
        kivact::ui::avatar_group((
            kivact::ui::avatar("AL").initials("AL"),
            kivact::ui::avatar("GH").initials("GH"),
            kivact::ui::avatar("AT").initials("AT"),
        ))
        .size(ControlSize::Large)
        .max(3usize)
        .total(6usize),
    ))
    .style(style().gap(12))
}
```

- Badge variants are `Default`, `Secondary`, `Destructive`, `Outline`, `Ghost` and `Link`. `.icon(..)` goes before the label and `.end(..)` after it, both at the badge's icon size. A badge becomes a button when you give it `.on_press(..)`.
- `kivact::ui::avatar(name).src(Some(asset))` reads reactive images. Without a picture it shows initials from the name; `.initials("CN")` gives others. Sizes are `ControlSize::Small`, `Medium` and `Large`. `.status(Some(Tone::Success))` draws a semantic corner dot, `.status_icon(icon(..))` puts an icon in it, and `.status_content(view)` accepts custom corner content. `.name_tooltip(true)` shows the name in a tooltip; the Basic theme leaves it off unless asked.
- `kivact::ui::avatar_group(children)` overlaps its avatars. `.size(..)` is the size of all of them. `.max(limit)` bounds visible children, and `.total(count)` includes participants not yet loaded; the overflow disc shows the actual remainder.

## Show code with a copy button

`kivact::ui::code_block(source)` owns selection, scrolling and clipboard feedback. `.highlight(..)` colors it: `syntax_highlighter(rust_tokens)` is ready for Rust, and plain code needs no highlighter. `.on_copy(..)` observes a copy after Core writes the clipboard:

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn snippet() -> impl Element {
    let source = "fn main() {\n    println!(\"Hello, Kivact!\");\n}";
    kivact::ui::code_block(source)
        .highlight(kivact::ui::syntax_highlighter(kivact::ui::rust_tokens))
        .title("main.rs")
        .line_numbers(true)
        .style(style().width(pct(100)))
}
```

- `.max_height(..)` makes a long block scroll, `.highlight_lines(vec![2])`, `.added_lines(..)` and `.removed_lines(..)` mark lines, `.variant(basic::CodeBlockSize::Sm)` is the compact size, and `.footer(..)` adds a line below the block.
- For another language, pass your own function to `syntax_highlighter`: it returns the byte ranges of the tokens with their `kivact::ui::SyntaxKind`. The colors are the theme's syntax variables (`kivact::ui::theme::syntax`).
- The code font is `Geist Mono`; register it as described in [Theme and tokens](theme-and-tokens.md#choose-the-fonts). Without it a system monospace font is used.
- After a successful copy the button reads "Copied" for a moment. The words come from `code_block.*` messages.

## Show a conversation

Use one `kivact::ui::chat_message(content)` for each entry, with `.author(..)`, `.avatar(..)` and `.footer(..)` as needed. `.sender(ChatSender::User)` puts it at the end side. Its content is usually a `chat_bubble(..)`, whose colors `basic::ChatBubbleVariant` selects; a bubble also works alone. `.reactions(..)` and `.reactions_side(..)` put a small row over the bubble's edge. Put messages in a row from one sender in `basic::message_group(..)`, and several bubbles of one message in `basic::bubble_group(..)`, which keep them close together.

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn conversation() -> impl Element {
    kivact::ui::chat_thread(column((
        kivact::ui::chat_message(
            kivact::ui::chat_bubble("Lunch at noon?")
                .variant(basic::ChatBubbleVariant::Secondary),
        )
        .author("Ada"),
        kivact::ui::chat_message(kivact::ui::chat_bubble("Sounds good."))
            .sender(kivact::ui::ChatSender::User),
    )).style(style().gap(6)))
    .style(style().height(240).width(360))
}
```

`chat_thread` provides the semantic log, scrolling and jump-to-latest action. Give it a bounded height. Core follows new content until the reader scrolls away; it resumes when the reader reaches the end or uses the jump action. `.button_variant(..)` and `.button_size(..)` change the button.

To move the thread from the app, make its handle with `use_chat_thread` and pass it with `.api(thread)`. Messages in a `chat_thread_item(id, content)` can be scrolled to (give the items to `chat_thread` directly or through a `for_each`, not inside a `column`), and `.scroll_anchor(true)` puts a new one at the start of the view with the answer growing below it:

```rust,no_run
use kivact::interaction::use_chat_thread;
use kivact::prelude::*;
use kivact::ui::{ChatSender, chat_bubble, chat_message, chat_thread, chat_thread_item};

#[component]
fn questions() -> impl Element {
    let thread = use_chat_thread();
    let sent = signal(vec!["What is a signal?".to_owned()]);
    let messages = for_index(sent, |index, question| {
        chat_thread_item(
            format!("question-{index}"),
            chat_message(chat_bubble(text(question))).sender(ChatSender::User),
        )
        .scroll_anchor(true)
    });
    column((
        button("First question").on_press(move || {
            thread.scroll_to_item("question-0");
        }),
        chat_thread(messages)
            .api(thread)
            .start_button(true)
            .style(style().height(240)),
    ))
}
```

`thread.can_scroll_to_start()`, `thread.can_scroll_to_end()` and `thread.visible_items()` tell where the reader is. A part inside the thread gets the handle from `kivact::ui::use_chat_thread_context()`.

## Show slides

`kivact::ui::carousel(index, slides)` shows a row of slides a part at a time; `index` is the signal with the current one:

```rust,no_run
use kivact::prelude::*;
use kivact::ui::{CarouselAlign, card, carousel};
use std::time::Duration;

#[component]
fn highlights() -> impl Element {
    let index = signal(0usize);
    let slides = vec![card(text("Fast")), card(text("Small")), card(text("Native"))];
    carousel(index, slides)
        .items_per_view(1.5)
        .align(CarouselAlign::Center)
        .looping(true)
        .autoplay(Duration::from_secs(5))
        .style(style().width(320))
}
```

`.align(..)` puts the current slide at the start, in the middle or at the end of the view. `.autoplay(..)` moves on after each interval; it rests while the pointer or the focus is in the carousel, and does nothing when the system asks for reduced motion. `.button_variant(..)` and `.button_size(..)` change the two buttons.

Files, dates and work in progress have parts of their own:

```rust,no_run
use kivact::prelude::*;
use kivact::ui::icon_button;
use kivact_ui_basic as basic;

#[component]
fn sent_files() -> impl Element {
    column((
        basic::marker("Today").variant(basic::MarkerVariant::Separator),
        basic::attachment_group((
            basic::attachment("report.pdf")
                .icon(icon("file-text"))
                .description("PDF · 2.4 MB")
                .actions(icon_button("x", "Remove report.pdf"))
                .on_press(|| println!("open")),
            basic::attachment("photos.zip")
                .icon(icon("file"))
                .description("Uploading · 64%")
                .status(basic::AttachmentStatus::Uploading),
        )),
        basic::marker(basic::shimmer("Reading 2 files")),
    ))
    .style(style().gap(12).width(360))
}
```

- `basic::attachment(title)` is one file. `.status(..)` is `Idle`, `Uploading`, `Processing`, `Error` or `Done`; the buttons in `.actions(..)` stay apart from `.on_press(..)`, which opens the file. `basic::attachment_group(..)` lays files in a row that scrolls sideways.
- `basic::marker(content)` is a note between messages, and `.variant(..)` draws lines beside it or under it. With `.on_press(..)` it is a button.
- `basic::shimmer(text)` runs a band of light over a line while `.active(..)` is true. Under reduced motion the text stays plain.

## Show activity details

`basic::trace` lists what a program did. Each `trace_line(title)` can have an `.icon(..)`, a `.description(..)` such as the time it took, and a `.status(..)`. A line with `.detail(|| ..)` opens when it is pressed; pass `.open(binding)` to open it from the app:

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn activity() -> impl Element {
    basic::trace((
        basic::trace_line("Read the settings").description("0.2s"),
        basic::trace_line("Ran the tests")
            .status(basic::TraceStatus::Error)
            .detail(|| text("2 of 14 tests failed.")),
        basic::trace_line("Looking for the cause").status(basic::TraceStatus::Running),
    ))
}
```

## Write prose

`basic::paragraph`, `lead`, `large`, `small` and `muted` are the text styles of a page, `basic::blockquote` a quotation, `basic::bullet_list(items)` a list with dots and `basic::inline_code(value)` a name from the code. Keys a reader presses together go into `basic::kbd_group(..)` around `kivact::ui::kbd_key(..)`. `basic::scroll_area(content)` scrolls a long text with a thin bar; give it a height.

## Show items, cards, headings and figures

`kivact::ui::item_list(children)` groups standard `item_row(title)` rows. `basic::ItemVariant` (`Default`, `Outline`, `Muted`) and `basic::ItemSize` (`Default`, `Sm`, `Xs`) are given with `.variant(..)`, on a row or on the list for all its rows. `.media(..)`, `.actions(..)`, `.header(..)` and `.footer(..)` take any view; with `basic::ItemMediaVariant::Image` a picture fills a square of 40, 32 or 24 px, after the size. `.on_press(..)` makes the whole row pressable, and `.separated(true)` on the list draws a rule between the rows.

Standard cards use `kivact::ui::card(content)` with views in `.header(..)`, `.media(..)` and `.footer(..)`. `basic::card_header(title).description(..).action(..)` makes the usual header (its title can be any view, and `.description_first(true)` puts the description over it), and `.header_divider(true)` on the card draws a rule under it. `.variant(basic::CardSize::Sm)` gives 12 px of padding instead of 16 px, `.gap(..)` any other value, and `.flush(true)` lets the content touch the card's edges.

Headings use `kivact::ui::heading(text, level)` and the theme keeps the original Basic typography. Progress supports `ProgressVariant::Bar`, `Ring` and `Gauge` through `.variant(..)`; all three use the Basic primary and muted palette. For a fixed media ratio, put `.aspect_ratio(width / height)` in the style of the picture or of the box around it. Statistics and description lists use the standard `stat` and `description_list` components.

## See also

- [Forms](forms.md): inputs, pickers and validation.
- [Theme and tokens](theme-and-tokens.md): chart and code colors follow the theme's variables.
- Rustdoc: `cargo doc -p kivact-ui-basic --open` for the chart, table and code block types, and `cargo doc -p kivact-ui --open` for `data_table`.
