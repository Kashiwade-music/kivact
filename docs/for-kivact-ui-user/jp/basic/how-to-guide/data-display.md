# データを表示する: 表、グラフ、バッジ、アバター、コード

[English](../../../en/basic/how-to-guide/data-display.md)

この手引きでは、利用者が編集せず読むための情報の見せ方を説明します。小さな静的な表、並べ替えと絞り込みのできるデータテーブル、グラフ、状態のバッジ、アバター、コードのブロックです。[チュートリアル](../getting-started/README.md)を終えていることを前提にしています。

キットはデータを持ちません。コレクションは普通の `Vec`（または、その変化に表示が追従するようシグナルに入れたもの）として渡します。利用者の操作（コピーの要求、選択）は、アプリが処理するシグナルかコールバックを通って戻ります。

## 小さな静的な表を出す

`kivact::ui::table` は、手で組んだ内容のための部品です。見出し、本体、必要なら末尾から組み立てます。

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

列はすべての行で共通です。各列は一番広いセルの幅になり、全体で表の幅を満たします。1 つのセル（ふつうは見出し）に `.width(..)` を与えると、その列の幅が固定されます。置き場所より広い表は横にスクロールします。`.caption(..)` は表の下の文で、表の名前にもなります。行は選択できます。`kivact::ui::table_row(..).selected(move || chosen.get() == index).on_press(move || chosen.set(index))` のように書きます。

## 並べ替え・絞り込み・選択・ページ送りのある多数の行を出す

実際のデータには、標準の `kivact::ui::data_table(rows, key, columns)` を使います。テーマは Lyra の見た目で描きます。各 `DataColumn` はタイトルと、セルのテキストを作る関数を持ちます。任意の修飾子で、並べ替え（`.compare(..)`）、絞り込み（`.filter(..)`）、右寄せ（`.numeric(true)`）を足せます。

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

- 行の型には `Clone + PartialEq` が必要です。テーブルは、変わった部分だけを更新するために行を比べます。キーの関数（ここでは `p.id`）は、各行に選択とフォーカスのための安定した同一性を与えます。選択はキーを保持し、行の番号は保持しません。
- `selection`、`sort`、`filter`、`page` は、どれもアプリが持つ任意のシグナルです。利用者が見出し、チェックボックス、ページのボタンをクリックすると、テーブルがそれらに書き込みます。アプリからも書き込めます（たとえば選択を消すなど）。`sort` は `Option<(列の番号, 向き)>` を持ちます。
- `.row_label(..)` は各行のアクセシブルな名前を与えます。スクリーンリーダーは、そのチェックボックスについてこの名前を読み上げます。
- `.toolbar(|context| view)` はテーブルの上の領域を置き換えます。shadcn のデータテーブルのように、絞り込みの欄と「列」のメニューを並べられます。`.row_actions(width, |row| view)` は末尾にコントロールの列（行ごとの「...」メニュー）を足します。カタログのデータテーブルのページで、両方の例を見られます。
- テーブル自身の文言（`Filter...`、`No results found.`、`Page 1 of 3` など）は `data_table.*` のメッセージから来ており、置き換えられます。[テーマと変数](theme-and-tokens.md#フォントを選ぶ)を参照してください。

## グラフを描く

`basic::chart(series, rows)` は、棒、折れ線、面、円、レーダー、放射のグラフを描きます。`ChartSeries` は系列の名前を持ち、各 `ChartRow` は見出しと、系列ごとに 1 つの値を持ちます。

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

- `.kind(..)` は `Bar`（既定）、`Line`、`Area`、`Pie`、`Radar`、`Radial` のどれかです。円と放射のグラフでは、各系列は全行の値の合計で大きさが決まる扇形や輪になります。`.inner_radius(..)` は円を輪にし、`.center(view)` はその中央に内容を置きます。たとえば `basic::chart_total(1125.0).label("Visitors")` を置けます。レーダーのグラフは、行ごとに 1 本の軸を持ちます。`.stacked(true)` は棒や面を積み上げます。
- 系列は、テーマの 5 つのグラフの色を順に使うので、テーマを切り替えると色も変わります。1 つを固定するには `ChartSeries::new(..).color(rgb(0x2563eb))` を、テーマごとに色を変えるには自分の色の変数で `.color(Color::var(&MY_COLOR_VAR))` を指定します。`.icon("app-window")` を付けると、凡例と吹き出しで、色の印の代わりにそのアイコンが出ます。
- `.orientation(kivact::view::Orientation::Horizontal)` は棒を横に並べます。`.curve(..)` は線と面の形を決め、`.dots(true)` は点を描きます。`.value_format(|v| format!("{v:.0}k"))` は、軸と吹き出しで値の読み方を変えます。既定では、値はアプリのロケールに従い、桁区切りと最大 3 桁の小数で表示されます（en-US なら `1,234.5`、de-DE なら `1.234,5`）。
- 目盛り線、項目のラベル、吹き出しは最初から出ています。`.grid(false)`、`.category_axis(false)`、`.tooltip(false)` で消せます。`.value_axis(true)` と `.legend(basic::ChartLegend::Bottom)`（または `Top`）は残りの部品を足します。グラフの下のラベルは、重なりそうなものを最後のラベルから順に間引きます。`.label_gap(32)` で間隔を広げられます。系列に `.fade_to(0.1)` を付けると、面が軸に向かって薄くなります。グラフの幅は指定したとおりになり、`.style(..)` で高さを決めない限り、形は 16:9 です。
- 行のシグナル（`signal(Vec<ChartRow>)`）を `data` に渡すと、グラフがその場で更新されます。
- ホバーすると、値を示す吹き出しが出ます。グラフにフォーカスがあるときは、矢印キーでも出せます。`.indicator(..)` は印を選び、`.tooltip_title_format(|label| ..)` は 1 行目の文を作り、`.tooltip_row(|series, value| view.into_view())` は系列の行を自分で組み立てます。グラフにはアクセシブルな要約もあり、その文言は `basic.chart.*` のメッセージから来ます。

## バッジで状態を、アバターで人を示す

バッジは小さなラベルです。アバターは、画像があればそれを、なければ代わりの文字を表示します。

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

- バッジの variant は `Default`、`Secondary`、`Destructive`、`Outline`、`Ghost`、`Link` です。`.icon(..)` はラベルの前、`.end(..)` は後ろに、バッジのアイコンの大きさで置かれます。`.on_press(..)` を渡すと、バッジはボタンになります。
- `kivact::ui::avatar(name).src(Some(asset))` は、リアクティブな画像を読みます。画像がなければ、名前から作ったイニシャルを出します。`.initials("CN")` で別の文字にできます。サイズは `ControlSize::Small`、`Medium`、`Large` です。`.status(Some(Tone::Success))` は意味を表す角の点を描き、`.status_icon(icon(..))` はその中にアイコンを置き、`.status_content(view)` は独自の角のビューを受け取ります。`.name_tooltip(true)` は、名前を吹き出しで表示します。Basic のテーマは、頼まれない限りこれを出しません。
- `kivact::ui::avatar_group(children)` は、アバターを重ねて並べます。`.size(..)` は全員の大きさです。`.max(limit)` は表示する子の数を制限し、`.total(count)` は、まだ読み込まれていない参加者を含めます。はみ出しの円は、実際の残りの数を示します。

## コピーのボタン付きのコードを出す

`kivact::ui::code_block(source)` が、選択、スクロール、クリップボードのフィードバックを持ちます。色は `.highlight(..)` で付けます。Rust には `syntax_highlighter(rust_tokens)` をそのまま使えます。ただのコードなら、ハイライターは要りません。`.on_copy(..)` は、中核がクリップボードに書いたあとのコピーを観察します。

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

- `.max_height(..)` は長いブロックをスクロールさせます。`.highlight_lines(vec![2])`、`.added_lines(..)`、`.removed_lines(..)` は行に印を付けます。`.variant(basic::CodeBlockSize::Sm)` は小さいサイズ、`.footer(..)` はブロックの下に 1 行を足します。
- ほかの言語では、独自の関数を `syntax_highlighter` に渡します。関数は、トークンのバイト範囲と `kivact::ui::SyntaxKind` を返します。色はテーマの構文の変数（`kivact::ui::theme::syntax`）です。
- コードのフォントは `Geist Mono` です。[テーマと変数](theme-and-tokens.md#フォントを選ぶ)の説明に従って登録してください。登録しないときは、システムの等幅フォントが使われます。
- コピーに成功すると、ボタンは少しのあいだ「Copied」と表示します。その語は `code_block.*` のメッセージから来ます。

## 会話を出す

項目ごとに `kivact::ui::chat_message(content)` を 1 つずつ使い、必要に応じて `.author(..)`、`.avatar(..)`、`.footer(..)` を付けます。`.sender(ChatSender::User)` は、メッセージを末尾の側に置きます。内容は普通 `chat_bubble(..)` で、その色は `basic::ChatBubbleVariant` で選びます。吹き出しだけでも使えます。`.reactions(..)` と `.reactions_side(..)` は、吹き出しの縁に小さな行を重ねます。同じ人の続くメッセージは `basic::message_group(..)` に、1 つのメッセージの複数の吹き出しは `basic::bubble_group(..)` に入れると、近くに並びます。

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

`chat_thread` は、意味を持つログ、スクロール、最新へ移動する操作を提供します。高さに上限を与えてください。中核は、読者がスクロールして離れるまで新しい内容に追従し、読者が末尾に着くか移動の操作を使うと追従を再開します。ボタンの見た目は `.button_variant(..)` と `.button_size(..)` で変えます。

アプリから会話を動かすには、`use_chat_thread` でハンドルを作り、`.api(thread)` で渡します。`chat_thread_item(id, content)` に入れたメッセージへは移動できます（項目は `column` で包まず、`chat_thread` に直接か `for_each` で渡します）。`.scroll_anchor(true)` を付けると、新しいメッセージが表示の先頭に来て、応答はその下に伸びます。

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

`thread.can_scroll_to_start()`、`thread.can_scroll_to_end()`、`thread.visible_items()` で読者の位置が分かります。会話の中の部品は、`kivact::ui::use_chat_thread_context()` でハンドルを受け取ります。

## スライドを出す

`kivact::ui::carousel(index, slides)` は、並んだスライドを一部ずつ表示します。`index` は現在のスライドの signal です。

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

`.align(..)` は、現在のスライドを表示の先頭、中央、末尾のどこに置くかを決めます。`.autoplay(..)` は、指定した間隔で次へ進みます。ポインターかフォーカスがカルーセルの中にあるあいだは止まり、システムが動きを減らす設定のときは動きません。`.button_variant(..)` と `.button_size(..)` は 2 つのボタンの見た目を変えます。

ファイル、日付、進行中の作業には専用の部品があります。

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

- `basic::attachment(title)` は 1 つのファイルです。`.status(..)` は `Idle`、`Uploading`、`Processing`、`Error`、`Done` のどれかです。`.actions(..)` のボタンは、ファイルを開く `.on_press(..)` とは別に押せます。`basic::attachment_group(..)` は、横にスクロールする 1 行にファイルを並べます。
- `basic::marker(content)` はメッセージの間に置く注記で、`.variant(..)` で両側や下に線を引けます。`.on_press(..)` を付けるとボタンになります。
- `basic::shimmer(text)` は、`.active(..)` が true のあいだ、1 行の文字の上に光の帯を走らせます。動きを減らす設定では、ふつうの文字のままです。

## 活動の詳細を出す

`basic::trace` は、プログラムが行ったことを並べます。`trace_line(title)` の各行には、`.icon(..)`、かかった時間などの `.description(..)`、`.status(..)` を付けられます。`.detail(|| ..)` のある行は、押すと開きます。アプリから開くには `.open(binding)` を渡します。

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

## 文章を書く

`basic::paragraph`、`lead`、`large`、`small`、`muted` はページの文字の書式です。`basic::blockquote` は引用、`basic::bullet_list(items)` は点の付いた一覧、`basic::inline_code(value)` はコードの中の名前を表します。同時に押すキーは、`kivact::ui::kbd_key(..)` を `basic::kbd_group(..)` で囲みます。`basic::scroll_area(content)` は、長い内容を細いバーでスクロールさせます。高さを指定してください。

## 項目、カード、見出し、数値を出す

`kivact::ui::item_list(children)` は、標準の `item_row(title)` の行をまとめます。`basic::ItemVariant`（`Default`、`Outline`、`Muted`）と `basic::ItemSize`（`Default`、`Sm`、`Xs`）は `.variant(..)` で渡します。行に渡すとその行に、リストに渡すとすべての行に効きます。`.media(..)`、`.actions(..)`、`.header(..)`、`.footer(..)` にはどんなビューも置けます。`basic::ItemMediaVariant::Image` を渡すと、画像がサイズに応じて 40、32、24 px の正方形を満たします。`.on_press(..)` は行全体を押せるようにし、リストの `.separated(true)` は行の間に罫線を引きます。

標準のカードは `kivact::ui::card(content)` を使い、`.header(..)`、`.media(..)`、`.footer(..)` にビューを置きます。よくある見出しは `basic::card_header(title).description(..).action(..)` で作り、タイトルにはどんなビューも置け、`.description_first(true)` は説明をタイトルの上に置きます。カードの `.header_divider(true)` がその下に罫線を引きます。`.variant(basic::CardSize::Sm)` は余白を 16 px から 12 px にし、`.gap(..)` はほかの値にし、`.flush(true)` は内容をカードの端まで広げます。

見出しには `kivact::ui::heading(text, level)` を使い、テーマは元の Basic の文字組みを保ちます。進捗は `.variant(..)` で `ProgressVariant::Bar`、`Ring`、`Gauge` に対応し、3 つとも Basic の primary と muted のパレットを使います。大きさを一定の比率にするには、画像か、それを囲む箱のスタイルに `.aspect_ratio(width / height)` を置きます。統計と説明のリストは、標準の `stat` と `description_list` の部品を使います。

## 関連

- [フォームを作る](forms.md): 入力、ピッカー、検証。
- [テーマと変数](theme-and-tokens.md): グラフとコードの色はテーマの変数に従います。
- リファレンス: グラフ、表、コードブロックの型は `cargo doc -p kivact-ui-basic --open`、`data_table` は `cargo doc -p kivact-ui --open`。
