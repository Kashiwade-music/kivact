# ダイアログ、シート、ポップオーバー、メニュー、トーストを出す

[English](../../../en/basic/how-to-guide/overlays.md)

この手引きでは、ページの上に何かを重ねる方法を説明します。ダイアログ、確認、横のシート、下のドロワー、ポップオーバー、ホバーカード、メニュー、トーストです。[チュートリアル](../getting-started/README.md)を終えていて、アプリが `basic::theme` を使っていることを前提にしています。

これらのほとんどは、キット固有の部品ではありません。ダイアログ、アラートのダイアログ、シートは、`.kind(..)` を変えた標準の `dialog(title, open)` です。ポップオーバーはそれをトリガーに付けたもので、メニューは標準の `menu(..)`、トーストは標準の `toast_region` と `use_toaster` です。テーマが Lyra の見た目で描きます。スワイプできるドロワーもこの標準のダイアログを使います。ホバーのプレビューは、Basic の面の recipe を使う標準の `kivact::ui::hover_card` です。

これらすべてに共通する 2 つの規則があります。

- **開いた状態はアプリが持ちます。** ダイアログ、シート、ドロワーは、`signal(bool)` が `true` のあいだ表示されます。ボタンがそれを `true` にします。中身やフッターに置いた `dialog_close(label)` は、シグナルを渡さなくても、自分を囲むものを閉じます。Escape でも閉じ（`false` を書き込み）、フォーカスは、それを開いたコントロールに戻ります。
- **中身は開くたびに作ります。** `.content(..)` と `.footer(..)` は、重ねるものが開くときに実行される関数を受け取ります。そのため、閉じているものは何もコストがかからず、開き直すと新しく始まります。残すべきものは、クロージャの外のシグナルに持たせてください。

## ダイアログを出す

ダイアログはモーダルです。閉じるまでフォーカスは中に留まり、中身の最初にフォーカスできるコントロール（ここでは入力欄）から始まります。隅に閉じるボタンを描きます。`.closable(false)` で取り除けます。`dialog_close` は `Outline` の見た目のボタンで、`button` のオプションをすべて使えます。タイトルはダイアログのアクセシブルな名前でもあります。`.hide_title(true)` は名前を残したまま、見出しを表示しません。

```rust,no_run
use kivact::prelude::*;
use kivact::ui::dialog_close;

#[component]
fn edit_profile() -> impl Element {
    let open = signal(false);
    let name = signal(String::from("Ada"));
    column((
        button("Edit profile")
            .variant(kivact::ui::ButtonVariant::Outline)
            .on_press(move || open.set(true)),
        dialog("Edit profile", open)
            .description("Make changes to your profile here.")
            .content(move || text_input(name).label("Name"))
            .footer(|| dialog_close("Save changes").variant(ButtonVariant::Primary)),
    ))
}
```

## 確認を求める

アラートのダイアログは、種類 `AlertModal` のダイアログです。外をクリックしても閉じないので、利用者は末尾のボタンのどれかで答えなければなりません（Escape ではまだ取り消せます）。隅に閉じるボタンはありません。

```rust,no_run
use kivact::prelude::*;
use kivact::ui::{DialogKind, dialog_close};
use kivact_ui_basic as basic;

#[component]
fn delete_chat() -> impl Element {
    let open = signal(false);
    let deleted = signal(false);
    column((
        button("Delete chat")
            .variant(kivact::ui::ButtonVariant::Danger)
            .on_press(move || open.set(true)),
        basic::muted(move || if deleted.get() { "Chat deleted." } else { "Chat kept." }),
        dialog("Delete chat?", open)
            .kind(DialogKind::AlertModal)
            .description("This will permanently delete this conversation.")
            .footer(move || {
                (
                    dialog_close("Cancel"),
                    dialog_close("Delete")
                        .variant(ButtonVariant::Danger)
                        .on_press(move || deleted.set(true)),
                )
            }),
    ))
    .style(style().gap(12))
}
```

末尾はボタンのタプルを返します。`dialog_close` に付けた `.on_press(..)` は、ダイアログが閉じる前に実行され、エラーを返すとダイアログは開いたままです。フォーカスは最初のボタンから始まるので、安全な選択（Cancel）を先に置いてください。アラートのダイアログの variant は次のとおりです。

- `.variant(basic::AlertDialogSize::Sm)` は、幅の狭い、中央に置かれた 320 px のダイアログにします。末尾の 2 つのボタンは幅を等分します。
- `.media(|| basic::alert_dialog_media("trash-2"))` は、タイトルの横にアイコンを表示します。ダイアログに `.variant(basic::AlertDialogMediaVariant::Destructive)` を付けると、アイコンの箱が赤みを帯びます。

## シートを端から出す

シートは、種類 `Sheet(edge)` のダイアログです。

```rust,no_run
use kivact::prelude::*;
use kivact::ui::{DialogKind, dialog_close};
use kivact::geometry::Edge;
use kivact_ui_basic as basic;

#[component]
fn notifications() -> impl Element {
    let open = signal(false);
    column((
        button("Notifications")
            .variant(kivact::ui::ButtonVariant::Outline)
            .on_press(move || open.set(true)),
        dialog("Notifications", open)
            .kind(DialogKind::Sheet(Edge::Right))
            .description("Choose what you want to hear about.")
            .content(|| basic::muted("No new notifications."))
            .footer(|| dialog_close("Close")),
    ))
}
```

`Edge` は `Left`、`Right`、`Top`、`Bottom` のどれかです。利用者が端の外へスワイプして閉じられるパネルには、種類 `Drawer(edge)` を使います。指ではどこでもスワイプできます。`.drag_handle(true)` は、マウスでも引けるハンドルを付けます。`.snap_points([..])` は止まる大きさをいくつか与え、ドロワーの中から開いたドロワーはその上に重なります。

```rust,no_run
use kivact::prelude::*;
use kivact::ui::dialog_close;

#[component]
fn move_goal() -> impl Element {
    let open = signal(false);
    let goal = signal(350);
    column((
        button("Open drawer")
            .variant(kivact::ui::ButtonVariant::Outline)
            .on_press(move || open.set(true)),
        kivact::ui::dialog("Move goal", open)
            .kind(kivact::ui::DialogKind::Drawer(kivact::geometry::Edge::Bottom))
            .drag_handle(true)
            .description("Set your daily activity goal.")
            .content(move || text(move || format!("{} calories/day", goal.get())))
            .footer(move || {
                (
                    dialog_close("Submit").variant(ButtonVariant::Primary),
                    dialog_close("Cancel"),
                )
            }),
    ))
}
```

ダイアログとホバーカードは、置いた場所では何も描きません。`.style(..)`、`.variant(..)`、`.test_id(..)` はパネルに付きます。たとえば `.style(style().width(480))` は、パネルの幅を 480 px にします。

## ポップオーバーをボタンに付ける

ポップオーバーは、種類 `Popover` のダイアログです。`.attach(trigger)` でトリガーから開き、`.placement(..)` でトリガーのどの側に出し、どうそろえるかを決めます。

```rust,no_run
use kivact::prelude::*;
use kivact::ui::DialogKind;
use kivact::view::{OverlayAlign, Placement};

#[component]
fn dimensions() -> impl IntoView {
    let width = signal(String::from("100%"));
    dialog("Dimensions", signal(false))
        .kind(DialogKind::Popover)
        .placement(Placement::Below.align(OverlayAlign::Start))
        .description("Set the dimensions for the layer.")
        .content(move || field("Width", text_input(width)))
        .attach(button("Open popover").variant(ButtonVariant::Outline))
}
```

- 位置は `Placement::Above`、`Below`（既定）、`Start`、`End` です。`.align(OverlayAlign::Start)` を付けると、ポップオーバーをトリガーの中央ではなく始まりにそろえます。ウィンドウに収まらないときは、反対側に回ります。
- ポップオーバーはモーダルではありません。Escape、外のクリック、フォーカスがそれとトリガーの両方から離れたときに閉じます。

## ホバーで中身を見せる

`kivact::ui::hover_card` は、ポインターがトリガーの上に留まると開きます。600 ms で開き、ポインターが離れて 300 ms 後に閉じます。これらは `.open_delay(..)` と `.close_delay(..)` で変えられます。

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn mention() -> impl IntoView {
    kivact::ui::hover_card(|| {
        column((
            text("@kivact").style(style().font_weight(600)),
            basic::muted("A native GUI framework for Rust."),
        ))
        .style(style().gap(8))
    })
    .attach(button("@kivact").variant(kivact::ui::ButtonVariant::Link))
}
```

ポップオーバーと同じく、`.placement(..)` を受け取ります。たとえば `Placement::Below.align(OverlayAlign::Start)` です。これはプレビューなので、利用者が操作する必要があるものにはポップオーバーを使ってください。

## ボタンや右クリックからメニューを開く

メニューは標準の `menu(label, entries).on_activate(choose)` です。`entries` は `MenuEntry` の一覧で、`choose` は利用者が選んだ項目のキーを受け取ります。`.attach(trigger)` はボタンから開き、`.attach_context(target)` は `target` の上での右クリックで開きます。

```rust,no_run
use kivact::prelude::*;
use kivact_ui_basic as basic;

#[component]
fn account_menu() -> impl Element {
    let picked = signal(String::from("Nothing chosen yet."));
    let entries = vec![
        MenuEntry::heading("My account"),
        MenuEntry::item("profile", "Profile").with_icon("user").with_shortcut("Ctrl+P"),
        MenuEntry::item("settings", "Settings").with_icon("settings").disabled(true),
        MenuEntry::separator(),
        MenuEntry::item("logout", "Log out").with_icon("log-out").destructive(true),
    ];
    column((
        menu("Account", entries).on_activate(move |key: &'static str| {
            picked.set(format!("Chosen: {key}"))
        })
        .attach(button("Account").variant(kivact::ui::ButtonVariant::Outline)),
        basic::muted(picked),
    ))
    .style(style().gap(12))
}

#[component]
fn context_menu() -> impl IntoView {
    let area = node()
        .role(Role::Group)
        .name("Notes")
        .focusable(true)
        .style(style().width(240).height(96).border(1, basic::BORDER))
        .child(text("Right click here"));
    menu("Notes menu", vec![MenuEntry::item("copy", "Copy"), MenuEntry::item("paste", "Paste")]).on_activate(|_key: &'static str| {})
    .attach_context(area)
}
```

- 項目の種類: `item`、`checkbox(key, label, checked)`、`radio`、`heading`（ラベル）、`separator`、`submenu(key, label, entries)`。項目は `.with_icon(name)`、`.with_shortcut(text)`、`.disabled(true)`、`.destructive(true)` を持てます。項目の種類に合わない修飾子は、使い方の誤りです。
- メニューは状態を持ちません。チェックと選択の項目では、`entries` をシグナルを読むクロージャにし、選んでもメニューが閉じないように `.keep_open(true)` を足します。`choose` のクロージャがシグナルを更新すると、次の一覧が新しい印を表示します。

```rust,no_run
use kivact::prelude::*;

#[component]
fn view_menu() -> impl IntoView {
    let status = signal(true);
    let position = signal("bottom");
    let entries = move || {
        vec![
            MenuEntry::heading("Appearance"),
            MenuEntry::checkbox("status", "Status bar", status.get()).keep_open(true),
            MenuEntry::separator(),
            MenuEntry::radio("top", "Top", position.get() == "top").keep_open(true),
            MenuEntry::radio("bottom", "Bottom", position.get() == "bottom").keep_open(true),
        ]
    };
    menu("View", entries).on_activate(move |key: &'static str| match key {
        "status" => status.update(|on| *on = !*on),
        other => position.set(other),
    })
    .attach(button("View").variant(kivact::ui::ButtonVariant::Outline))
}
```

- ウィンドウの上部のメニューバーは `kivact::ui::menubar(menus)` です。[ナビゲーション](navigation.md)を参照してください。

## 検索できる一覧からコマンドを実行する

`kivact::ui::command_palette(commands)` は、コマンドの一覧に検索欄を付けたものです。`.open(signal)` を付けるとダイアログになり、付けなければページの一部になります。

```rust,no_run
use kivact::interaction::Command;
use kivact::prelude::*;
use kivact::ui::command_palette;

#[component]
fn commands(open: Signal<bool>) -> impl Element {
    let last = signal("none");
    column((
        text(move || format!("Last command: {}", last.get())),
        command_palette(vec![
            Command::new("new", "New file").with_group("File").with_hint("Ctrl N"),
            Command::new("open", "Open file").with_group("File"),
            Command::new("theme", "Toggle theme").with_group("View"),
        ])
        .title("Command Palette")
        .description("Search for a command to run...")
        .closable(true)
        .open(open)
        .on_activate(move |key| last.set(key)),
    ))
}
```

- `on_activate` は、コマンドのキー（`Command::new` の最初の引数）を受け取ります。コマンドを実行するとダイアログは閉じます。
- `.title(..)` と `.description(..)` は支援技術が読み上げるもので、画面には描きません。`.closable(true)` は閉じるボタンを加えます。Escape と外側を押す操作では、いつでも閉じます。
- 同じ `with_group` を持つ隣り合ったコマンドは、1 つの見出しの下に並び、グループの間には線が入ります。`with_hint` はショートカットを表示するだけです。キーの割り当てはアプリが行います。

## トーストを出す

トーストのリージョンは、アプリのルートの近くに一度だけ配置します。そうすると、どのハンドラーからもトーストを push できます。

```rust,no_run
use kivact::prelude::*;
use kivact::interaction::{Toast, Tone, use_toaster};
use kivact::ui::{toast_region};

#[component]
fn root() -> impl Element {
    column((
        button("Create event")
            .variant(kivact::ui::ButtonVariant::Outline)
            .on_press(|| {
                use_toaster().push(
                    Toast::new("Event has been created")
                        .tone(Tone::Success)
                        .description("Sunday, December 03, 2023 at 9:00 AM"),
                );
            }),
        toast_region(use_toaster()),
    ))
}
```

- `.tone(..)` は `Neutral`（アイコンなし）、`Success`、`Info`、`Warning`、`Danger` です。テーマが色調のアイコンを描き、`Warning` と `Danger` は、スクリーンリーダーにより緊急に読み上げられます。
- トーストは 5 秒後に閉じます。`.duration(Some(Duration::from_secs(2)))` で変えられ、`.duration(None)` は消されるまで残します。`push` は id を返します。`use_toaster().dismiss(id)` で、そのトーストを消せます。
- `.action("Undo", move || ..)` はボタンを足します。押すとクロージャが実行され、トーストが消えます。クロージャはトーストのものなので、押したハンドラーがトーストを組み立てて push できます。
- 進行中の作業には `Toast::loading("Saving…")` を push します。スピナーが出て、そのまま残ります。作業が終わったら `use_toaster().update(id, Toast::new("Saved"))` で同じトーストの内容を替えると、そこから時間が進みます。
- 複数のトーストは、最新のものの後ろに、最大 3 つまで重なります。ポインターが載っているか、フォーカスが中にあると、一覧に開き、開いているあいだは、すべてのトーストの時間が止まります。指やペンで右へ払うと、トーストが消えます。

## 関連

- [フォームを作る](forms.md): ダイアログの中身を欄に入れ、閉じる前に検証します。
- [ナビゲーション](navigation.md): メニューバー、ナビゲーションメニュー、サイドバー。
- [テーマと変数](theme-and-tokens.md): 重なる部品がテーマの切り替えに追従する仕組み。
- リファレンス: `dialog`、`drawer`、`hover_card`、`menu`、`Toast` は `cargo doc -p kivact-ui --open`、キットの variant は `cargo doc -p kivact-ui-basic --open`。
