# ナビゲーションを作る: サイドバー、タブ、パンくず、メニューバー、ページネーション

[English](../../../en/basic/how-to-guide/navigation.md)

この手引きでは、利用者がアプリの中を移動できるようにする方法を説明します。サイドバーのあるアプリの枠、ページの中のタブ、パンくず、メニューバー、上部のナビゲーションメニュー、ページ番号です。[チュートリアル](../getting-started/README.md)を終えていることを前提にしています。

これらの部品はどれも、現在の位置を持ちません。位置はシグナル（`page`、`current` など）で持ち、部品に渡して、そのシグナルが示すものを表示します。何かを押すとシグナルが書き換わり、残りの画面がそれに追従します。

## サイドバーのあるアプリの枠を作る

`kivact::ui::sidebar_provider(open, sidebar, page)` は、ページの領域の横にサイドバーを置き、`open` のシグナルを両者で共有します。サイドバーはクロージャで渡します。幅の狭いウィンドウでは、横に置く代わりにシートの中に表示するからです。メニューのボタンは `.active(..)` で現在のページを示し、`.on_press(..)` で切り替えます。

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn shell() -> impl Element {
    let open = signal(true);
    let page = signal("home");
    let entry = move |key: &'static str, label: &'static str, name: &'static str| {
        kivact::ui::sidebar_menu_button(label)
            .icon(icon(name))
            .active(move || page.get() == key)
            .on_press(move || page.set(key))
    };
    let sidebar = move || {
        kivact::ui::sidebar()
            .rail(true)
            .header(basic::large("Acme Inc"))
            .content(
                kivact::ui::sidebar_group("Application").content(kivact::ui::sidebar_menu((
                    entry("home", "Home", "house"),
                    entry("inbox", "Inbox", "inbox"),
                    entry("settings", "Settings", "settings"),
                ))),
            )
    };
    let content = column((
        row((
            kivact::ui::sidebar_trigger(),
            basic::separator()
                .orientation(kivact::view::Orientation::Vertical)
                .style(style().height(16)),
            kivact::ui::breadcrumb(move || vec![
                kivact::interaction::ListItem::new("root", "Acme"),
                kivact::interaction::ListItem::new("current", page.get().to_string()),
            ]),
        ))
        .style(style().height(48).padding_x(12).gap(8).align_items(Align::Center)),
        kivact::ui::heading(move || page.get().to_string(), 4).style(style().padding(12)),
    ))
    .style(style().flex_grow(1));
    column(
        kivact::ui::sidebar_provider(open, sidebar, content)
            .collapsible(kivact::ui::SidebarCollapsible::Icon),
    )
    .style(
        style()
            .size(pct(100), pct(100))
            .background(basic::BACKGROUND)
            .color(basic::FOREGROUND),
    )
}
```

- プロバイダーは親を埋めます。枠の大きさが決まっているなら、親に幅と高さを与えてください。
- プロバイダーの `.collapsible(..)` は、閉じたときの動きを決めます。`Offcanvas`（既定）はサイドバーを画面の外へ滑らせ、`Icon` はラベルが吹き出しになったアイコンの 48 px の列に縮め、`None` は閉じられなくします。`.rail(true)` は、端に細い帯を足して開閉を切り替えます。
- `kivact::ui::sidebar_trigger()`、レール、Ctrl+B（macOS では Cmd+B）は、どれも `open` に書き込みます。幅が 768 px より狭いウィンドウでは、代わりにシートを開閉します。この幅はプロバイダーの `.sheet_below(..)` で変えられ、0 にするとシートを使いません。ウィンドウのどこでもショートカットが効くようにするには、プロバイダーをアプリのルートのビューにしてください。
- `.side(kivact::ui::SidebarSide::Right)` はサイドバーを右に移し、`.variant(kivact::ui::SidebarVariant::Floating)` か `Inset` は枠の形を変えます。`.width(..)` は開いたサイドバーの幅を決め、プロバイダーの `.header(..)` はサイドバーとページの両方の上に帯を置きます。
- `.header(..)`、`.content(..)`、`.footer(..)` はビューを受け取ります。グループは `kivact::ui::sidebar_group(label)` で作り、`.content(..)` と任意の `.action(..)` を持たせます。`.open(signal)` を渡すと、見出しを押してグループを開閉できます。グループの間は `kivact::ui::sidebar_separator()` で区切ります。
- 行には `.badge(..)`、押すと開く `.menu(..)`、`kivact::ui::sidebar_action(label)` で作る `.action(..)` を付けられます。`.sub(..)` は行の下に `kivact::ui::sidebar_menu_sub_button(label)` のリストを置き、`.open(signal)` を渡すと、行を押してそのリストを開閉できます。
- サイドバーに検索欄を置くには `kivact::ui::sidebar_input(signal)` を使います。名前は `.label(..)` で付けます。
- プロバイダーの中のビューは、`kivact::ui::use_sidebar()` でサイドバーの `show()`、`hide()`、`toggle()` を呼び、`is_open()`、`is_icon_only()`、`is_sheet()` を読めます。
- カタログの Blocks のページに、サイドバーを使ったページ全体の例があります。

## タブで表示を切り替える

タブは標準の `tabs(label, items, value)` です。`current` は選ばれたタブのキーを持ち、それは必ず選択肢のどれかです。`.content(|key| ..)` は、選ばれたキーのパネルを作ります。

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn account() -> impl Element {
    let current = signal("account");
    let options = vec![
        ListItem::new("account", "Account"),
        ListItem::new("password", "Password"),
        ListItem::new("billing", "Billing").disabled(true),
    ];
    tabs("Settings", options, current)
        .variant(basic::TabsVariant::Line)
        .content(|key| {
            let (title, body) = match key {
                "account" => ("Account", "Make changes to your account here."),
                _ => ("Password", "Change your password here."),
            };
            column((kivact::ui::heading(title, 4), basic::muted(body))).style(style().gap(8).padding_top(16))
        })
}
```

- 既定は箱のような見た目です。`.variant(basic::TabsVariant::Line)` は、下線の見た目にします。
- `.orientation(Orientation::Vertical)` は、タブをパネルの横に縦に並べます。
- `.end(view)` は、ボタンやメニューなどのビューをタブの行の末尾に置きます。`.stretch(true)` は、行の幅全体をタブで分け合います。
- 最初の引数はタブの一覧のアクセシブルな名前です。矢印キーでタブのあいだを移動できます。

## ページや文の中にリンクを置く

`kivact::ui::link(label)` は、何かを開く文字です。`kivact::ui::link_text(parts)` は、リンクを含む段落です。文字列、`span(..)`、`link_span(label, on_press)` を 1 つの文章につなぎ、リンクは周りの語と一緒に折り返します。リンク自体は移動しません。押したときの処理が移動します。

```rust,no_run
use kivact::prelude::*;
use kivact::ui::{LinkUnderline, link, link_span, link_text};

#[component]
fn sign_up_notes() -> impl Element {
    let page = signal("sign-up");
    column((
        link("Forgot your password?")
            .underline(LinkUnderline::Hover)
            .on_press(move || page.set("reset")),
        link_text((
            "By continuing you agree to our ",
            link_span("Terms of Service", move || page.set("terms")),
            " and ",
            link_span("Privacy Policy", move || page.set("privacy")),
            ".",
        )),
    ))
    .style(style().gap(12).max_width(320))
}
```

- リンクは、周りのフォントと色を引き継ぎます。`.underline(..)` は `Always`、`Hover`、`Never` のどれかです。指定しなければテーマが決めます（ここでは常に下線を引きます）。
- `.external(true)` は、アプリの外へ出るリンクにアイコンを付け、支援技術向けの名前に「(opens outside the app)」を加えます。
- Tab は、段落の中のものも含めてすべてのリンクに届き、Enter で開きます。行き先ではなく操作なら `button` を使います。`.variant(ButtonVariant::Link)` でリンクのような見た目にできます。

## 利用者が今どこにいるかを示す

キー付きの `ListItem` を `kivact::ui::breadcrumb(items)` に渡します。最後の項目が現在のページです。`.on_activate(..)` は、前の項目のキーを受け取ります。

```rust,no_run
use kivact::prelude::*;

#[component]
fn trail() -> impl Element {
    let at = signal(String::from("Components"));
    kivact::ui::breadcrumb(move || vec![
        kivact::interaction::ListItem::new("home", "Home"),
        kivact::interaction::ListItem::new("components", "Components"),
        kivact::interaction::ListItem::new("current", at.get()),
    ])
    .on_activate(move |key| at.set(if key == "home" { "Home" } else { "Components" }.into()))
}
```

無効な項目はリンクになりません。省いた階層には、`.item(..)` で項目名の代わりに `basic::breadcrumb_ellipsis()` やメニューを描きます。項目の間の山形はテーマが描き、読む方向に従います。`.separator(|| view)` で差し替えられます。

## メニューバーを追加する

`kivact::ui::menubar(menus)` は、標準のメニューの一覧を受け取り、その名前を 1 行に表示します。`.on_activate(..)`、`.placement(..)`、`.width(..)` はメニューごとに指定します。

```rust,no_run
use kivact::prelude::*;
use kivact::ui::menubar;
use kivact_ui_basic as basic;

#[component]
fn bar() -> impl Element {
    let last = signal(String::from("Nothing chosen yet."));
    let choose = move |key: &'static str| last.set(format!("Chosen: {key}"));
    column((
        menubar([
            menu(
                "File",
                [
                    MenuEntry::item("new", "New tab").with_shortcut("Ctrl+T"),
                    MenuEntry::separator(),
                    MenuEntry::item("print", "Print...").with_shortcut("Ctrl+P"),
                ],
            )
            .on_activate(choose),
            menu(
                "Edit",
                [
                    MenuEntry::item("undo", "Undo").with_shortcut("Ctrl+Z"),
                    MenuEntry::item("redo", "Redo").with_shortcut("Ctrl+Y"),
                ],
            )
            .on_activate(choose),
        ])
        .style(style().width(240)),
        basic::muted(last),
    ))
    .style(style().gap(12))
}
```

項目は、どのメニューとも同じ `MenuEntry` の値です（項目、チェックと選択の項目、見出し、サブメニュー。[オーバーレイ](overlays.md#ボタンや右クリックからメニューを開く)を参照してください）。メニューの項目にクロージャを渡すと、項目がシグナルに従います。バーはシステムのメニューを奪いません。ウィンドウの中の普通の行です。

## ページの上部からセクションへリンクする

`navigation_menu(label, items)` は、ナビゲーションの項目の行です。`NavigationItem::link(label, action)` は、押されると `action` を実行します。`NavigationItem::panel(label, content)` は、項目の下にパネルを開きます。`content` はパネルのビューを、開くたびに作ります。パネルの中の行には `navigation_menu_link(title)` を使います。

```rust,no_run
use kivact::prelude::*;
use kivact::ui::{NavigationItem, navigation_menu, navigation_menu_link};
use kivact_ui_basic as basic;

#[component]
fn top_nav() -> impl Element {
    let clicks = signal(0usize);
    let getting_started = move || {
        column((
            navigation_menu_link("Introduction")
                .description("How the pieces fit together."),
            navigation_menu_link("Installation")
                .description("Add the crates to your project.")
                .icon(icon("download")),
        ))
        .style(style().width(320))
    };
    column((
        navigation_menu(
            "Navigation",
            [
                NavigationItem::panel("Getting started", getting_started),
                NavigationItem::link("Docs", move || clicks.update(|n| *n += 1)).current(true),
                NavigationItem::link("Community", || ()).disabled(true),
            ],
        )
        .indicator(true),
        basic::muted(move || format!("Docs pressed: {}", clicks.get())),
    ))
    .style(style().gap(12))
}
```

`.current(..)` は、利用者が今いるページに印を付けます。どちらの種類の項目にも、`navigation_menu_link` にも使えます。`.disabled(..)` は 1 つの項目を無効にし、メニューに付けると行全体を無効にします。`.indicator(true)` は、開いているパネルのトリガーの下に印を描きます。ポインターが項目から隣の項目へ移ると、新しいパネルはその項目のある側から滑り込みます。

## 利用者がペインの大きさを変えられるようにする

`kivact::ui::split(sizes, panes)` は、隣り合うペインの間にハンドルを置きます。`sizes` は、ペインごとの割合を持つシグナルです。空のあいだ、ペインは既定の大きさになります。

```rust,no_run
use kivact::prelude::*;
use kivact::ui::{split, split_pane};

#[component]
fn workspace() -> impl Element {
    let sizes = signal(Vec::new());
    let files = split_pane(text("Files"))
        .default_size(0.25)
        .min_size(0.15)
        .max_size(0.4)
        .collapsible(true);
    split(sizes, (files, text("Editor")))
        .grip(true)
        .style(style().height(240))
}
```

- 制限のないペインは、ビューをそのまま渡します。`split_pane(view)` には `.min_size(..)`、`.max_size(..)`、`.default_size(..)` を付けられます。どれも 0 から 1 の割合です。ハンドルをダブルクリックすると、既定の大きさに戻ります。
- `.collapsible(true)` のペインは、最小よりずっと小さくドラッグすると閉じます。ハンドルにフォーカスがあるときは、Enter で閉じたり開いたりします。閉じた大きさは `.collapsed_size(..)` で、省略すると 0 です。
- 大きさをピクセルで持つペインと、残りを埋めるペインの組には `kivact::ui::splitter` を使います。同じ `collapsible`、`collapsed_size`、`default_size` をピクセルで受け取ります。

## 長い一覧をページ送りする

`kivact::ui::pagination(count, page)` は、前へと次へのボタンとページ番号を表示します。多いときは省略記号を使います。`page` は 0 から始まるシグナル、`count` はページ数です。

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn pager() -> impl Element {
    let page = signal(0usize);
    column((
        kivact::ui::pagination(12usize, page),
        basic::muted(move || format!("Page {} of 12", page.get() + 1)),
    ))
    .style(style().gap(12).align_items(Align::Center))
}
```

- `.label_format(|number| format!("p.{number}"))` は、ページ番号の読み方を変えます。
- `.arrows(false)` は前へと次へのボタンを外します。`.mode(PaginationMode::Arrows)` はそのボタンだけを表示します。`.has_more(true)` は、総数がまだ分からないときに使います。
- 表示するセルの中身を変えるには `.item(|cell| ..)` を使います。選択と移動は、ページのバインディングがこれまでどおり持ちます。
- 「Previous」「Next」の語と accessible label は `pagination.*` のメッセージから来ます。差し替えられます。[テーマと変数](theme-and-tokens.md#フォントを選ぶ)を参照してください。
- 表の行をページ送りするなら、`data_table(..).page(page, size)` にページ送りが組み込まれています。[データを表示する](data-display.md)を参照してください。

## 関連

- [オーバーレイ](overlays.md): メニュー、ポップオーバー、ダイアログ。
- [データを表示する](data-display.md): 並べ替えとページ送りのあるテーブル。
- リファレンス: サイドバーの部品とナビゲーションの部品は `cargo doc -p kivact-ui --open`。
