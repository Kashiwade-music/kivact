# フォームを作る: field、検証、ピッカー、ワンタイムコード

[English](../../../en/basic/how-to-guide/forms.md)

この手引きでは、キットを使ってフォームを作る方法を説明します。欄にラベルを付けて検証し、欄をまとめ、入力欄にアイコンやボタンを付け、選択の部品（コンボボックス、日付ピッカー、カレンダー）と、キットのワンタイムコードを使います。[チュートリアル](../getting-started/README.md)を終えていることを前提にしています。

基本の部品（`text_input`、`text_area`、`checkbox`、`switch`、`radio_group`、`select`、`slider`）は標準コンポーネントで、テーマが Lyra の見た目を与えます。どの部品も、アプリが持つシグナルを編集します。フォームが「送信」されるのは、アプリのコードがそのシグナルを読むときです。たいていは、ボタンの `on_press` の中です。

## 欄にラベルを付けて検証する

`field(label, control)` は、見えるラベルとコントロールを組にします。`.hint(..)` はその下に説明を足し、`.error(..)` は値が `Some` のあいだメッセージを出します。`.errors(..)` は複数のメッセージを受け取り、重複を除いて箇条書きにします。エラーは `memo` でシグナルから計算します。

```rust,no_run
use kivact::prelude::*;

#[component]
fn email_field() -> impl Element {
    let email = signal(String::from("ada@"));
    let error = memo(move || {
        let email = email.get();
        (!email.contains("@example.com")).then(|| "Use an @example.com address.".to_string())
    });
    field("Email", text_input(email))
        .hint("We never share it.")
        .error(error)
        .style(style().width(320))
}
```

エラーが `Some` のあいだ、ラベルは赤くなり、コントロールは無効な状態として印が付き、メッセージはアラートとして読み上げられます。ラベルはコントロールのアクセシブルな名前になるので、両方に同じ語を書いてください（`field("Email", text_input(..))`）。ラベルを押すと、コントロールにフォーカスが移るか、コントロールが切り替わります。

送信を止めるには、同じシグナルから `can_submit` の memo を作り、ボタンに使います。

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn sign_up() -> impl Element {
    let email = signal(String::new());
    let accepted = signal(false);
    let created = signal(false);
    let error = memo(move || {
        let email = email.get();
        (!email.is_empty() && !email.contains('@')).then(|| "Enter an email address.".to_string())
    });
    let ready = memo(move || !email.get().is_empty() && error.get().is_none() && accepted.get());
    basic::field_group((
        field("Email", text_input(email)).error(error),
        checkbox("I accept the terms", accepted),
        button("Create account")
            .disabled(move || !ready.get())
            .on_press(move || created.set(true)),
        basic::muted(move || {
            if created.get() {
                "Account created."
            } else {
                ""
            }
        }),
    ))
    .style(style().width(320))
}
```

## 欄をまとめる

`basic::field_group((..))` は、欄をキットの間隔で積み重ねます。`basic::field_set(..)` は、凡例と説明を持つまとまりです。`basic::field_separator()` は欄のあいだに罫線を引きます。罫線にラベルを付けるには `.text("Or")` を渡します。1 つの質問のチェックボックスやラジオの選択肢は、まとまりの中で `basic::choice_group(..)` に入れると、間隔が詰まります。`.variant(basic::FieldLegendVariant::Label)` を付けると、凡例がラベルと同じ小さな文字になります。

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn address() -> impl Element {
    let (name, city) = (signal(String::new()), signal(String::new()));
    basic::field_set(basic::field_group((
        field("Name", text_input(name)),
        basic::field_separator().text("Or"),
        field("City", text_input(city)).hint("Where you live."),
    )))
    .legend("Address")
    .description("Used to ship your order.")
    .style(style().width(320))
}
```

スイッチのように、それ自体がラベルを持つコントロールは、その文字と並べたほうが読みやすくなります。`FieldOrientation::Horizontal` を指定すると欄が横並びになり、ラベルはコントロールの代わりに欄が表示します。

```rust,no_run
use kivact::prelude::*;
use kivact::ui::FieldOrientation;

#[component]
fn marketing() -> impl Element {
    let on = signal(true);
    field("Marketing emails", switch("Marketing emails", on))
        .hint("Receive news and offers.")
        .orientation(FieldOrientation::Horizontal)
        .style(style().width(420))
}
```

## 入力欄の中にアイコン・文字・ボタンを置く

`kivact::ui::input_group(input)` は、入力欄と付属の部品を 1 つの枠にまとめます。名前は `.label(..)` で付けるか、`field` に入れて付けます。入力欄に自分の名前がなければ、その名前が入力欄の名前になります。フィールドの説明、エラー、必須の印も入力欄に付きます。`.start(..)` と `.end(..)` は、ビューまたはビューのタプルを受け取ります。付属の部品を押すと、入力欄にフォーカスが移ります。普通の文字には `kivact::ui::input_addon(..)` を、操作には普通の `button(..)` を使います。付属のボタンは、枠に収まるように既定で最も小さいサイズになります。

```rust,no_run
use kivact::prelude::*;

#[component]
fn search_and_copy() -> impl Element {
    let query = signal(String::new());
    let url = signal(String::from("https://example.com"));
    column((
        kivact::ui::input_group(text_input(query).placeholder("Search..."))
        .label("Search")
        .start(icon("search"))
        .end(kivact::ui::input_addon("12 results"))
        .style(style().width(320)),
        kivact::ui::input_group(text_input(url))
        .label("Link")
        .end(
            button("Copy")
                .variant(ButtonVariant::Ghost)
                .icon(icon("copy"))
                .on_press(|| {}),
        )
        .style(style().width(320)),
    ))
    .style(style().gap(12))
}
```

- `text_area(signal)` は、複数行のテキストで入力欄の代わりになります。`.block_start(..)` と `.block_end(..)` は、その上か下に付属の部品（文字数のカウンターなど）を置きます。`.dividers(true)` は、それらと本文のあいだに線を引きます。
- `.invalid(true)` は、グループ全体を無効な状態として印を付けます。

## 長い一覧から 1 つか複数の選択肢を選ぶ

`kivact::ui::combobox(items, selected)` は、絞り込みの付いた一覧を持つテキストボックスです。項目は `ListItem` です。選択の型がモードを決めます。`signal(None)`（`Option<K>`）は 1 つを選び、`signal(Vec::new())` は複数を選びます。取り外せるチップを出すには `.layout(ComboboxLayout::chips())` を足します。`ComboboxLayout::trigger()` はテキストボックスをボタンのポップアップの中に置き、`ComboboxLayout::Field { toggle: false, .. }` は開閉の矢印を出しません。

```rust,no_run
use kivact::prelude::*;

#[component]
fn frameworks() -> impl Element {
    let items = vec![
        ListItem::new("next", "Next.js"),
        ListItem::new("remix", "Remix"),
        ListItem::new("astro", "Astro"),
    ];
    let one = signal(None);
    let many = signal(vec!["next"]);
    column((
        kivact::ui::combobox(items.clone(), one)
            .placeholder("Select a framework")
            .name("Framework")
            .clearable(true)
            .style(style().width(260)),
        kivact::ui::combobox(items, many)
            .layout(kivact::ui::ComboboxLayout::chips())
            .placeholder("Add framework")
            .name("Frameworks")
            .style(style().width(360)),
    ))
    .style(style().gap(12))
}
```

- 名前は `.name(..)` で設定します。目に見えるラベルを出すには、コンボボックスを `field` で囲みます。
- `.empty_text("No frameworks found.")` は、絞り込みに一致する項目がないときの文言を置き換えます。`.disabled(true)` で無効にできます。
- 項目が少ないなら、標準の `select(items, signal).label("Language")` のほうが簡単です。`basic::native_select(items, signal)` は、ブラウザ標準の枠の見た目の select です。

## 日付または期間を選ぶ

`kivact::ui::date_input(date).attach(button)` は、自分のボタンからカレンダーを開きます。付けたボタンが、その文字、プレースホルダー、形式を持ちます。`date_range_input` も同じ形で期間を編集します。

```rust,no_run
use kivact::i18n::{CalendarDate, DateRange};
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn dates() -> impl Element {
    let due = signal(Some(CalendarDate::new(2026, 10, 3)));
    let stay = signal(None::<DateRange>);
    column((
        kivact::ui::date_input(due)
            .presentation(kivact::ui::DatePresentation::Desktop)
            .attach(
                button(move || {
                    due.get().map_or_else(
                        || "Pick a due date".to_owned(),
                        |d| format!("{:04}/{:02}/{:02}", d.year(), d.month(), d.day()),
                    )
                })
                .name("Due date")
                .icon(icon("calendar"))
                .variant(kivact::ui::ButtonVariant::Outline)
                .style(style().width(280)),
            ),
        kivact::ui::date_range_input(stay)
            .presentation(kivact::ui::DatePresentation::Desktop)
            .calendar(|c| c.number_of_months(2))
            .attach(
                button("Choose stay")
                    .name("Stay")
                    .variant(kivact::ui::ButtonVariant::Outline)
                    .style(style().width(300)),
            ),
    ))
    .style(style().gap(12))
}
```

`.calendar(|c| ..)` は、ポップアップのカレンダーを設定します。いつも表示しておくカレンダーには、`kivact::ui::calendar(signal)` を使います。1 日のシグナルでも期間のシグナルでも使え、どちらも同じ設定を受け取ります。

```rust,no_run
use kivact::i18n::{CalendarMonth, Weekday};
use kivact::prelude::*;

#[component]
fn weekdays_only() -> impl Element {
    kivact::ui::calendar(signal(None::<kivact::i18n::CalendarDate>))
        .default_month(CalendarMonth::new(2026, 10))
        .week_start(Weekday::Monday)
        .disabled_dates(|d| matches!(d.weekday(), Weekday::Saturday | Weekday::Sunday))
        .caption(kivact::ui::CalendarCaption::Dropdown)
}
```

月と曜日の名前、日付の整形は、有効な `Locale` から来ます。カレンダーの操作の文言は `calendar.*` のメッセージを使います。トリガーの中身には `Locale::format_date` かアプリの整形関数を使えます。

## ファイルを選ぶ

`kivact::ui::file_input(signal)` は、`<input type="file">` のような見た目です。押すとシステムのファイルダイアログが開き、選んだファイルのパスが `Signal<Option<PathBuf>>` に入ります。

```rust,no_run
use kivact::prelude::*;
use kivact::ui::file_input;
use std::path::PathBuf;

#[component]
fn picture_field() -> impl Element {
    let picture = signal(None::<PathBuf>);
    column((
        field(
            "Picture",
            file_input(picture).filters([("Images", ["png", "jpg"])]),
        ),
        button("Remove")
            .disabled(move || picture.get().is_none())
            .on_press(move || picture.set(None)),
    ))
    .style(style().gap(12))
}
```

- コントロールは、フォルダーを除いたファイル名を表示します。何も選ばずにダイアログを閉じると、値はそのままです。シグナルを `None` にすると空に戻ります。
- `.filters(..)` は、ダイアログで選べるファイルの種類を、拡張子とともに指定します。
- `.button_label(..)` と `.placeholder(..)` は、「Choose File」と「No file chosen」を置き換えます。ウィンドウに落としたファイルや、複数のファイルを受け取るには `kivact::ui::dropzone` を使います。

## ワンタイムコードを求める

`basic::input_otp(code, length)` は、文字ごとに 1 つのセルを表示し、`String` を編集します。利用者は、コード全体を入力するか貼り付けられます。

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn verify() -> impl Element {
    let code = signal(String::new());
    let done = signal(String::new());
    column((
        basic::input_otp(code, 6usize)
            .label("Verification code")
            .groups(vec![3_usize, 3])
            .pattern(basic::OtpPattern::Digits)
            .on_complete(move |code: String| done.set(code)),
        basic::muted(move || format!("Entered: {}", done.get())),
    ))
    .style(style().gap(8))
}
```

`.groups(vec![3_usize, 3])` は、区切り（線か、`.separator(..)` に渡したビュー）でセルを分けます。`.pattern(..)` は使える文字を制限します（既定は `Digits`、`Alphanumeric` なら英字も入ります）。`.on_complete(..)` は最後のセルが埋まったときに実行されます。`field(..)` の中では欄のラベルが名前になり、欄のエラーも表示に反映されます。それ以外の場所では `.label(..)` で名前を付けます。認証そのものはアプリが行います。

## 質問を 1 つずつ出す

`basic::questionnaire(steps, answers)` は、段階を 1 つずつ表示し、答えをシグナルに書きます。段階には選択肢、文字の入力欄、またはその両方を置けます。`.required(true)` でない段階は飛ばせます。数字キーで選び、Enter で次へ進みます。`.content(..)` がなければ、部品は縦に並びます。指定すると、自分で並べられます。次の例はカードに入れます。

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn survey() -> impl Element {
    let answers = signal(Vec::new());
    let steps = vec![
        basic::QuestionnaireStep::new("How did you hear about us?")
            .choices([
                basic::QuestionnaireChoice::new("search", "Search"),
                basic::QuestionnaireChoice::new("friend", "A friend"),
            ])
            .required(true),
        basic::QuestionnaireStep::new("Anything else?").input("Your answer"),
    ];
    basic::questionnaire(steps, answers)
        .on_submit(|sheet: Vec<basic::QuestionnaireAnswer>| println!("{sheet:?}"))
        .content(|| {
            let question = basic::use_questionnaire();
            kivact::ui::card(basic::questionnaire_choices())
                .header(
                    basic::card_header(text(question.title()))
                        .description(question.description())
                        .action(basic::questionnaire_progress()),
                )
                .footer(basic::questionnaire_actions())
        })
}
```

`basic::questionnaire_actions()` は、`questionnaire_previous`、`questionnaire_skip`、`questionnaire_next`、`questionnaire_submit` のボタンを持ちます。文言や順序を変えるには、1 つずつ置きます。`questionnaire_question` は題と選択肢、`questionnaire_error` は先へ進めない理由です。

## 関連

- [オーバーレイ](overlays.md): フォームをダイアログやシートに入れる。
- [ナビゲーション](navigation.md): 欄のページのあいだのタブやウィザード。
- リファレンス: `field_set`、`choice_group`、`questionnaire`、`input_otp` は `cargo doc -p kivact-ui-basic --open`、`combobox`、`date_input`、`calendar`、`field`、`input_group`、`select`、`text_input` は `cargo doc -p kivact-ui --open`。

グループの中のテキスト入力は、自分の枠を描きません。フォーカスと無効の状態は、グループが代わりに描きます。
