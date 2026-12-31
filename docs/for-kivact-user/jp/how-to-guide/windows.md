# 複数のウィンドウを開く

[English](../../en/how-to-guide/windows.md)

アプリは最初、main window という 1 つの OS ウィンドウで始まります。`window(title, open)` はもう 1 つ追加します。`open` が true の間だけ content が mount されて専用の OS ウィンドウに表示され、`open` が false になると content は unmount されてウィンドウが閉じます。content は、宣言した場所の context を引き継ぎます。React の Portal と同じです。

## ウィンドウを開く

`window` は view です。content に引き継がせたい context の中、開く操作の隣に置きます。

```rust
use kivact::prelude::*;
use kivact::view::{WindowMode, WindowPlacement};

fn editor() -> impl IntoView {
    let settings_open = signal(false);
    column((
        button("Settings").on_press(move || settings_open.set(true)),
        window("Settings", settings_open)
            .size(480, 360)
            .mode(WindowMode::Tool)
            .placement(WindowPlacement::CenterOnParent)
            .content(|| text("Settings go here")),
    ))
}
```

`title` は reactive です。closure か signal を渡すと、OS のタイトルがそれに従います。`open` は入力部品が取るのと同じ普通の `Signal<bool>` です。`true` を書くと content が新しいウィンドウに mount され、`false` を書くと unmount されてウィンドウが閉じます。宣言した owner が破棄されたときも閉じます。すでに開いているウィンドウの `open` に `true` を書き直しても何も起きません。前面には出ません（[ウィンドウを前面に出す](#ウィンドウを前面に出す)を参照）。

`content` はファクトリーです。ウィンドウを開くたびに、新しい owner の下で実行されます。その中で作った signal はウィンドウが閉じると破棄されるので、閉じても残す必要があるものはファクトリーの外で作ってハンドルを capture してください。dialog の content と同じ規則です。

## ウィンドウの閉じる操作とタイトルバー

タイトルバーの閉じるボタンと Alt+F4 は、ウィンドウに閉じる要求をします。`on_dismiss` があれば `DismissReason::WindowClose` で呼ばれます。`()` か `Handled::No` を返すと閉じます。`open` が false になり、content が unmount されます。`Handled::Yes` と `Handled::PreventDefault` は開いたままにし、エラーを返したハンドラーも開いたままにします（エラーは報告されます）。ウィンドウは既定で自分で閉じます。dialog と同じで、overlay とは違います。

```rust,test_harness
use kivact::prelude::*;
use kivact::view::DismissReason;

fn app() -> impl IntoView {
    let open = signal(false);
    let dirty = signal(true);
    column((
        button("Settings").on_press(move || open.set(true)),
        window("Settings", open)
            .content(|| text("Settings go here"))
            .on_dismiss(move |reason| match reason {
                DismissReason::WindowClose if dirty.get() => Handled::PreventDefault,
                _ => Handled::No,
            }),
    ))
}

fn main() -> kivact::Result<()> {
    App::new("Preferences").run(app)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_prevented_dismiss_keeps_the_window_open() {
        let screen = kivact::test::render(app);
        screen.get_by_role(Role::Button, "Settings").click();

        let settings = screen.window("Settings");
        settings.request_close();
        assert!(settings.is_open());
    }
}
```

`open` を自分で false にしたときは `on_dismiss` は呼ばれません。呼ばれるのは利用者の閉じる要求です。main window の閉じる操作は、`on_close_request` が続けると答えない限りアプリを終了します（後述）。`AppHandle::close`（後述）も dismiss ではなく、`on_dismiss` と `on_close_request` を実行しません。
`on_close_request` は、それを呼んだコンポーネントのウィンドウに効きます。main window、`window(..)`、foreign window のどれかです。main window 以外のウィンドウでは、`Handled::Yes` を返さないハンドラーは、閉じる操作をウィンドウの `on_dismiss(DismissReason::WindowClose)` へ進めます。

## コードからアプリを終了する

`platform::app_handle().close()` は、利用者が main window を閉じたときと同じように、ハンドラーからアプリを終了します。

```rust,no_run
use kivact::platform;
use kivact::prelude::*;

fn app() -> impl IntoView {
    button("Quit").on_press(|| platform::app_handle().close())
}
```

`App::handle()` はアプリを実行する前に同じハンドルを返すので、どのスレッドからでも終了できます。オーディオのセッションやサーバーのワーカーが、`std::process::exit` を使わずに UI を止める方法です。

```rust,no_run
use kivact::prelude::*;

fn main() -> kivact::Result<()> {
    let app = App::new("Synth").window_size(800, 500);
    let handle = app.handle();
    std::thread::spawn(move || {
        // Run the session here; on a failure or Ctrl+C:
        handle.close();
    });
    app.run(|| text("Working"))
}
```

- `close` はすぐに返ります。アプリの次のターンが終了を始め、キューに積んだ `queued_action` の実行は（最大 3 秒まで）終わりまで流れ、owner が破棄され、`App::run` が `Ok(())` を返します。
- ハンドルは 1 回の run に属します。`App::run` は `App` を消費するので 2 回目の run はなく、run が終わった後の `close` は何もしません。`App` は clone できません。`run` の前に `App::handle()` を取ると、ほかの場所からハンドルに届きます。
- run の前に `close` すると、`run` はウィンドウを開かずに `Ok(())` を返します。root は実行されません。
- 終了は dismiss ではありません。`on_dismiss` と `on_close_request` は実行されず、取り消せません。埋め込みの editor（`App::embed`）では `close` は root owner に `ErrorKind::Unsupported` を報告します。代わりに `Embedded` ハンドルを drop してください。
- UI スレッドが OS のモーダルループ（ファイルダイアログ、システムによるウィンドウの移動・リサイズ）の中にいる間は、ループから戻ったときに終了が始まります。

テストでは、root のセットアップで `platform::app_handle()` が返したハンドルを保持し、`Screen::has_exited` で確かめます。

```rust,test_harness
use kivact::platform;
use kivact::prelude::*;

fn app() -> impl IntoView {
    button("Quit").on_press(|| platform::app_handle().close())
}

fn main() -> kivact::Result<()> {
    App::new("Closer").run(app)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kivact::test::render_with_handle;

    #[test]
    fn closing_from_a_handler_exits_the_app() {
        let (screen, handle) =
            render_with_handle(kivact::test::RenderOptions::default(), || {
                (platform::app_handle(), app())
            });
        screen.get_by_role(Role::Button, "Quit").click();
        assert!(screen.has_exited());
        handle.close(); // after the run: nothing happens
    }
}
```

## アプリが閉じる前に確認する

利用者が main window を閉じる要求をすると（タイトルバー、Alt+F4）、アプリが終わる前に `platform::on_close_request` のハンドラーが登録した順に呼ばれます。ハンドラーが `Handled::Yes` か `Handled::PreventDefault` を返すか、失敗したとき（エラーは報告されます）はアプリは動き続けます。ほかのハンドラーも呼ばれます。`()` か `Handled::No` を返すと、閉じる操作は進みます。ハンドラーは、呼んだ owner が生きている間だけ登録されるので、`show` の枝の中のハンドラーは、その枝が unmount されると確認しなくなります。`on_close_request` は、それを呼んだコンポーネントのウィンドウに効きます。main window、`window(..)`、foreign window のどれかです。main window 以外のウィンドウでは、`Handled::Yes` を返さないハンドラーは、閉じる操作をウィンドウの `on_dismiss(DismissReason::WindowClose)` へ進めます。

未保存の変更があるアプリは、この仕組みで閉じる前に確認します。フラグは signal で、ハンドラーはフラグが立っている間アプリを開いたままにし、dialog のボタンが決めます。「保存しない」と保存に成功した「保存」は `app_handle().close()` を呼び、「キャンセル」は dialog を閉じるだけです。

```rust,test_harness
use kivact::platform;
use kivact::prelude::*;
use kivact::ui::DialogKind;

fn app() -> impl IntoView {
    let dirty = signal(true);
    let asking = signal(false);
    platform::on_close_request(move || {
        if dirty.get() {
            asking.set(true);
            Handled::Yes
        } else {
            Handled::No
        }
    });
    column((
        text(move || if dirty.get() { "Unsaved changes" } else { "Saved" }),
        dialog("Save changes?", asking)
            .kind(DialogKind::AlertModal)
            .content(|| text("Your changes are lost if you do not save them."))
            .footer(move || {
                row((
                    button("Don't save")
                        .variant(ButtonVariant::Outline)
                        .on_press(|| platform::app_handle().close()),
                    button("Cancel")
                        .variant(ButtonVariant::Outline)
                        .on_press(move || asking.set(false)),
                    button("Save").on_press(move || {
                        if save_document().is_ok() {
                            dirty.set(false);
                            asking.set(false);
                            platform::app_handle().close();
                        }
                    }),
                ))
                .style(style().gap(8))
            }),
    ))
}

/// Writes the document. Stands in for the app's own save code.
fn save_document() -> Result<(), UiError> {
    Ok(())
}

fn main() -> kivact::Result<()> {
    App::new("Editor").run(app)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancel_keeps_the_app_open_and_save_exits_it() {
        let screen = kivact::test::render(app);
        assert!(!screen.request_close(), "unsaved changes keep the app open");
        screen.get_by_role(Role::AlertDialog, "Save changes?");

        screen.get_by_role(Role::Button, "Cancel").click();
        assert!(!screen.has_exited());

        assert!(!screen.request_close());
        screen.get_by_role(Role::Button, "Save").click();
        assert!(screen.has_exited());
    }

    #[test]
    fn don_t_save_exits_without_saving() {
        let screen = kivact::test::render(app);
        assert!(!screen.request_close());
        screen.get_by_role(Role::Button, "Don't save").click();
        assert!(screen.has_exited());
    }
}
```

## ウィンドウのモードと配置

`.mode(..)` と `.placement(..)` は構造の option です。view を組み立てるときに決まる定数で、後から変わる Signal ではありません。

| `WindowMode` | 何か |
| --- | --- |
| `Normal`（既定） | タスクバーに自分の項目を持つ普通のウィンドウ |
| `Tool` | 親ウィンドウの上に留まり、タスクバーに項目を持たないユーティリティウィンドウ |
| `Modal` | 開いている間、親ウィンドウへのポインター、キーボード、支援技術の入力を受け付けないウィンドウ |

| `WindowPlacement` | どこに開くか |
| --- | --- |
| `Auto`（既定） | プラットフォームが決める場所。同じ親のウィンドウが開いていれば、最後に開いたものからタイトルバー 1 つ分、右下にずらした場所。main window はプライマリーモニターの作業領域の中央 |
| `CenterOnParent` | 宣言したウィンドウの中央 |
| `NextToParent` | 親ウィンドウの右。右に余地がなければ左、どちらにも余地がなければ `Auto` |

`.size(width, height)` はウィンドウを開くときの論理サイズ（既定 640 × 480）で、`.min_size(..)` は利用者が縮められる最小サイズです。どちらも開く瞬間の値で、開いた後は利用者が大きさを変えます。view を mount するときに `App::window_size` と同じ規則（論理ピクセルで 1 以上、有限）で一度だけ確かめます。不正なサイズは、宣言した owner に `ErrorKind::Message` として報告され、ウィンドウは開きません。`open` は変更されません。

Wayland では `platform::capabilities().get().window_placement` が false です。プラットフォームは `Auto` 以外の配置を無視します。ウィンドウは開きますが、指定した場所には置かれません。

## context は宣言した場所に従う（React の Portal と同じ）

content のファクトリーは、ウィンドウを宣言した owner の下で動きます。そのため、宣言した場所で使える context はすべてウィンドウの中でも使えます。`provide` の値、テーマ、ロケール、文言、文字の向き、エラーハンドラーです。React の `createPortal` と同じで、子は別の場所に描かれますが、書いた場所の context を見ます。

```rust,test_harness
use kivact::prelude::*;

#[derive(Clone, Copy)]
struct Draft {
    dirty: Signal<bool>,
}

fn form() -> impl IntoView {
    let draft = use_context::<Draft>();
    text(move || if draft.dirty.get() { "Unsaved changes" } else { "Saved" })
}

fn app() -> impl IntoView {
    let settings_open = signal(false);
    let dirty = signal(true);
    provide(Draft { dirty }, move || {
        column((
            button("Settings").on_press(move || settings_open.set(true)),
            window("Settings", settings_open).content(|| form()),
        ))
    })
}

fn main() -> kivact::Result<()> {
    App::new("Editor").run(app)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_reads_the_context_of_its_declaration() {
        let screen = kivact::test::render(app);
        screen.get_by_role(Role::Button, "Settings").click();
        screen.window("Settings").get_by_text("Unsaved changes");
    }
}
```

`form` はウィンドウのファクトリーの中で組み立てられるので、`window(..)` がツリーの別の場所にあっても `Draft` を読めます。ファクトリーの中で作った signal は、開くたびに最初からやり直しになります。外で作って capture した signal は、閉じても残ります。

## ウィンドウを前面に出す

`platform::focus_window()` は、呼び出した owner のウィンドウを前面に出し、キーボードのフォーカスを与えます。最小化したウィンドウは元に戻ります。前面に出したいウィンドウの中から呼びます。

```rust,no_run
use kivact::platform;
use kivact::prelude::*;

fn settings() -> impl IntoView {
    button("Bring this window to the front")
        .on_press(|| {
            spawn(platform::focus_window());
        })
}
```

- 最善の努力です。Windows はタスクバーの項目を点滅させるだけで、ウィンドウを前面に出さないことがあります。Wayland にはウィンドウを前面に出す方法がありません。capability は要りません。埋め込みのエディターでは `ErrorKind::Unsupported` で失敗します。
- すでに開いているウィンドウの `open` に `true` を書き直しても何も起きません。前面には出ません。別のウィンドウの操作から前面に出すには、signal でそのウィンドウに伝え、その content の中で作ったハンドラーか callback から `focus_window` を呼びます（次の節を参照）。

## 現在のウィンドウを問い合わせる

`platform` の問い合わせとサービスは、呼び出した owner のウィンドウを対象にします。`window_size`、`scale_factor`、`is_fullscreen`、`safe_area`、`keyboard_inset`、`theme_hint`、`is_surface_active`、`is_motion_reduced`、`pointer_settings` と、`request_window_size`、`set_fullscreen`、`set_window_visible`、`focus_window`、ファイルダイアログ（ダイアログの親）です。ハンドラーと callback は、実行した場所ではなく作った場所のウィンドウに属します。ウィンドウの中で使う callback は、そのウィンドウの content の中で作ってください。

間違い: callback を main window で作っているので、それが開くダイアログの親は main window になります。

```rust,no_run
use kivact::platform::{self, FileDialog};
use kivact::prelude::*;

fn app() -> impl IntoView {
    let open = signal(false);
    let choose = callback(|_| {
        spawn(async { let _ = platform::pick_file(FileDialog::default()).await; });
    });
    column((
        button("Settings").on_press(move || open.set(true)),
        window("Settings", open)
            .content(move || button("Choose a file…").on_press(choose)),
    ))
}
```

正しい: callback を設定の content の中で作っているので、ダイアログの親は設定ウィンドウになります。

```rust,no_run
use kivact::platform::{self, FileDialog};
use kivact::prelude::*;

fn app() -> impl IntoView {
    let open = signal(false);
    column((
        button("Settings").on_press(move || open.set(true)),
        window("Settings", open).content(|| {
            button("Choose a file…").on_press(|| {
                spawn(async { let _ = platform::pick_file(FileDialog::default()).await; });
            })
        }),
    ))
}
```

`request_window_size` と `set_fullscreen` も同じです。大きさやフルスクリーンを変えたいウィンドウの中で呼んでください。フォーカスもウィンドウごとにあります。`NodeRef::focus()` は、その node のウィンドウの中でフォーカスを移します。

## ウィンドウをテストする

テストでは、ウィンドウはそれぞれ独立した `Screen` です。`screen.window("設定")` はそのウィンドウが開くまで待ち（`find_by_*` と同じ時間上限）、ハンドルを返します。`screen.windows()` は開いているすべてのウィンドウを id の昇順で返します。main window が最初です。

```rust,test_harness
use kivact::prelude::*;
use kivact::test::{RenderOptions, render_with};
use kivact::ErrorKind;

fn app() -> impl IntoView {
    let settings_open = signal(false);
    column((
        button("Settings").on_press(move || settings_open.set(true)),
        window("Settings", settings_open).content(|| text("Settings go here")),
    ))
}

fn main() -> kivact::Result<()> {
    App::new("Editor").run(app)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_is_a_screen_of_its_own() {
        let screen = kivact::test::render(app);
        screen.get_by_role(Role::Button, "Settings").click();

        let settings = screen.window("Settings");
        settings.get_by_text("Settings go here");
        assert!(settings.is_open());

        settings.request_close();
        assert!(!settings.is_open());
    }

    #[test]
    fn windows_lists_the_open_windows() {
        let screen = kivact::test::render(app);
        screen.get_by_role(Role::Button, "Settings").click();

        let windows = screen.windows();
        assert_eq!(windows.len(), 2);
        assert_eq!(windows[0].title(), screen.title());
        assert_eq!(windows[1].title(), "Settings");
    }

    #[test]
    fn an_environment_with_one_window_reports_unsupported() {
        let screen = render_with(RenderOptions::default().single_window(), app);
        screen.get_by_role(Role::Button, "Settings").click();

        assert!(screen.query_by_text("Settings go here").is_none());
        assert!(screen.errors().iter().any(|error| *error.kind() == ErrorKind::Unsupported));
    }
}
```

規則:

- `screen.window(..)` の戻り値は一時値です。`Locator` を取る前にハンドルを `let` に入れてください。`let save = screen.window("設定").get_by_role(..);` はコンパイルできません（E0716）。`let` が生かすのはハンドルの値だけで、ウィンドウを開いたままにはしません（`open` に `false` を書けば閉じ、`is_open()` は false になります）。
- `is_open()` はウィンドウがまだ開いているかを返します。`request_close()` はタイトルバーと同じ閉じる要求なので、`on_dismiss` が実行されます。閉じたハンドルでウィンドウ向けの method を呼ぶと、「window <id> is closed」で失敗します。
- 同じ title のウィンドウが 2 つ開いていると、`window(title)` は曖昧な `get_by_*` と同じように失敗します。
- `RenderOptions::default().single_window()` は、追加のウィンドウを開けない環境を表します。どの `window` も `ErrorKind::Unsupported` を報告して開きません。ウィンドウを開けない経路をテストするときに使います。

## ウィンドウが使えない環境

`platform::capabilities().get().multi_window` は、最初のウィンドウより多くを開ける環境かを表します。埋め込みのエディター（embed）とモバイルでは false です。false の環境で `open` が true になると、Kivact は宣言した owner に `ErrorKind::Unsupported` のエラーを報告し（宣言ごとに一度）、ウィンドウを開きません。binding は変更しません。

埋め込みのエディターでは、`platform::focus_window()` も `ErrorKind::Unsupported` で失敗します。

## 別のライブラリが内容を描くウィンドウ

`foreign_window(title, open)` は、内容領域全体を 1 つのネイティブ子ウィンドウにしたウィンドウを開きます。プラグインのエディタなど、別のライブラリの UI を表示するためのものです。`on_ready`、`on_resize`、`on_destroy` が子ウィンドウに追随します。詳しくは [プラグインのエディタを専用のウィンドウに表示する](foreign-windows.md) を参照してください。

## 関連項目

- [ダイアログ、メニュー、ツールチップ、トーストを表示する](overlays.md): 1 つのウィンドウの中の overlay と、ウィンドウが dialog と共有する閉じる規則。
- [アプリをテストする](testing.md): 検索、操作、時間、失敗時の成果物。
- [プラットフォームのサービスを使う](platform-services.md): 上で挙げた問い合わせとサービス。
- API リファレンス: `cargo doc -p kivact --open` で `kivact::view` と `kivact::platform`。
