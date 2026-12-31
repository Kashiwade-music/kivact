# プラットフォームのサービスを使う

[English](../../en/how-to-guide/platform-services.md)

このガイドでは、オペレーティングシステムとのやり取り（テキストのコピーと貼り付け、ファイルやフォルダーの選択、ファイルマネージャーでのパスの表示、インストール済みフォントの一覧、アプリの一時停止への対応、ウィンドウの大きさの設定と読み取り）を説明します。すべて `kivact::platform` にあります。

システムに何かを依頼するサービスは、**future** を返す関数です。リクエストは、関数を*呼んだ時点*で送られ、future は答えを返します。使い方は 2 通りです。

- 答えが要らないときは `spawn(platform::copy_text("…"))` と書きます。失敗は、イベントハンドラのエラーと同じく、最も近い `on_error` に届きます。
- 結果が欲しいとき、または失敗を自分で扱いたいときは、`spawn`・`action`・`resource` の中で `.await` します。

呼び出せるのは、セットアップ、イベントハンドラ、タスクの中です。`memo` やレンダーエフェクトの中では呼べません。

## テキストをコピー・貼り付けする

```rust,test_harness
use kivact::platform;
use kivact::prelude::*;

#[component]
fn clipboard() -> impl Element {
    let pasted = signal(String::new());
    column((
        button("Copy").on_press(|| {
            spawn(platform::copy_text("Hello from Kivact"));
        }),
        button("Paste").on_press(move || {
            spawn(async move {
                let text = platform::read_text().await?;
                pasted.set(text);
                Ok::<(), UiError>(())
            });
        }),
        text(move || format!("Pasted: {}", pasted.get())),
    ))
    .style(style().gap(8).padding(12))
}

fn main() -> kivact::Result<()> {
    App::new("Clipboard").run(clipboard)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_and_paste_use_the_scripted_clipboard() {
        let screen = kivact::test::render(clipboard);
        screen.get_by_role(Role::Button, "Copy").click();
        assert_eq!(screen.clipboard().as_deref(), Some("Hello from Kivact"));

        screen.set_clipboard("from another app");
        screen.get_by_role(Role::Button, "Paste").click();
        screen.get_by_text("Pasted: from another app");
    }
}
```

`read_text` は、クリップボードにテキストがなければ空文字列を返します。テキスト入力は、コピー・切り取り・貼り付けを最初から自分で行います。これらの関数は、独自の「リンクをコピー」や「結果をコピー」ボタンに使ってください。

テストが示すのは、もう半分の話です。テストでは、クリップボードはメモリ上の代用品なので、本物のクリップボードに触れずに、アプリがコピーした内容を確かめたり、貼り付けられる内容を用意したりできます。

## ユーザーにファイル・複数のファイル・フォルダーを選んでもらう

`pick_file`・`pick_files`・`pick_folder`・`save_file` は、システム標準のダイアログを開きます。`FileDialog`（タイトル、開始ディレクトリ、提案するファイル名、フィルター）を受け取り、ユーザーがキャンセルすると `Ok(None)` で完了します。キャンセルはエラーではありません。

```rust,no_run
use kivact::platform::{self, FileDialog};
use kivact::prelude::*;

#[component]
fn open_document() -> impl Element {
    let status = signal(String::from("Nothing opened"));
    column((
        button("Open…").on_press(move || {
            spawn(async move {
                let options = FileDialog {
                    title: "Open a document".into(),
                    // (label, extensions without the dot)
                    filters: vec![("Text".into(), vec!["txt".into(), "md".into()])],
                    ..FileDialog::default()
                };
                match platform::pick_file(options).await? {
                    Some(path) => {
                        // Read on the blocking pool; `?` turns io::Error into UiError.
                        let text = kivact::task::blocking(move || std::fs::read_to_string(&path)).await?;
                        status.set(format!("Read {} bytes", text.len()));
                    }
                    None => status.set("Cancelled".into()),
                }
                Ok::<(), UiError>(())
            });
        }),
        text(move || status.get()),
    ))
    .style(style().gap(8).padding(12))
}

fn main() -> kivact::Result<()> {
    App::new("Open").run(open_document)
}
```

- `pick_files` は 1 つのダイアログで複数のファイルを選ばせ、システムが返す順で `Ok(Some(Vec<PathBuf>))` を返します。
- `pick_folder` が使うのは `title` と `directory` だけです。`file_name` と `filters` は無視されます。
- `save_file` は保存用の `pick_file` です。`file_name` で名前を提案できます。返るのはユーザーが選んだパスだけで、ファイルは作られません。書き込むのはあなたです。
- 選ばれたファイルの読み書きは普通のブロッキング I/O なので、上のように `blocking` で行います。[コンポーネントから非同期処理を実行する](async-and-tasks.md) を参照してください。

テストでは、ダイアログはスクリプトで答えます。ウィンドウは現れず、ユーザーが「何を選んだか」はテストが決めます。スクリプトのないダイアログはキャンセルされます。

```rust,test_harness
use std::path::PathBuf;
use kivact::platform::{self, FileDialog};
use kivact::prelude::*;

#[component]
fn export() -> impl Element {
    let status = signal(String::new());
    column((
        button("Export").on_press(move || {
            spawn(async move {
                let options = FileDialog {
                    title: "Export".into(),
                    file_name: Some("report.csv".into()),
                    ..FileDialog::default()
                };
                let message = match platform::save_file(options).await? {
                    Some(path) => format!("Saving to {}", path.display()),
                    None => "Cancelled".to_string(),
                };
                status.set(message);
                Ok::<(), UiError>(())
            });
        }),
        text(move || status.get()),
    ))
}

fn main() -> kivact::Result<()> {
    App::new("Export").run(export)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_test_decides_what_the_user_picks() {
        let screen = kivact::test::render(export);

        screen.respond_file_dialog(Some(PathBuf::from("out/report.csv")));
        screen.get_by_role(Role::Button, "Export").click();
        let expected = format!("Saving to {}", PathBuf::from("out/report.csv").display());
        screen.get_by_text(&expected);

        // No answer scripted: the dialog is cancelled.
        screen.get_by_role(Role::Button, "Export").click();
        screen.get_by_text("Cancelled");
    }
}
```

`pick_file`・`save_file`・`pick_folder` には `Screen::respond_file_dialog` を、`pick_files` には `respond_files_dialog` を使います。

## ファイルやフォルダーを開く、場所を表示する

`open_path` は、ファイルをシステムが関連付けたアプリで開き、フォルダーをファイルマネージャーで開きます。`reveal_path` は、ファイルマネージャーで対象を選択した状態で表示します。どちらもパスを受け取り、相対パスはプロセスのカレントディレクトリを基準に解決されます。

```rust,no_run
use kivact::platform;
use kivact::prelude::*;

#[component]
fn exported() -> impl Element {
    row((
        button("Open image").on_press(|| {
            spawn(platform::open_path("exports/frame.png"));
        }),
        button("Show in folder").on_press(|| {
            spawn(platform::reveal_path("exports/frame.png"));
        }),
    ))
    .style(style().gap(8).padding(12))
}

fn main() -> kivact::Result<()> {
    App::new("Exports").run(exported)
}
```

- Windows（エクスプローラー）と Linux（`xdg-open`）で使えます。それ以外では `ErrorKind::Unsupported` で失敗します。Linux の `reveal_path` は項目を選択できないため、その項目を含むフォルダーを開きます。
- `Ok(())` は、ハンドラを起動できたことを表します。その後どうなったかは報告されません。存在しないパスや、起動できないハンドラは、パスを含む `ErrorKind::Platform` のエラーになります。
- テストでは何も起動しません。`screen.opened_paths()` と `screen.revealed_paths()` が、アプリが依頼したパスを順に返します。`screen.fail_next_platform_request("理由")` で次のリクエストを失敗させれば、エラーメッセージのテストもできます。

### 失敗を自分で扱う

エラーを `on_error` に任せず、自分でユーザーに伝えたいときは、future を `await` してエラーの種類で `match` します。

```rust,no_run
use kivact::ErrorKind;
use kivact::platform;
use kivact::prelude::*;

fn open_with_message(path: &'static str, message: Signal<String>) {
    spawn(async move {
        match platform::open_path(path).await {
            Ok(()) => {}
            Err(error) if *error.kind() == ErrorKind::Unsupported => {
                message.set("This system cannot open files from here".into());
            }
            Err(error) => message.set(format!("Could not open it: {error}")),
        }
    });
}
```

## インストール済みのフォントを一覧する

`platform::font_families()` は、ウィンドウが使えるフォントのファミリー名を、重複なし・名前順・元の大文字小文字のまま返します。システムのフォントと、`Theme::with_fonts(..)` で登録したフォントが含まれます。呼び出した時点のスナップショットであり、リアクティブな値ではありません。

```rust,no_run
use kivact::prelude::*;

#[component]
fn font_list() -> impl Element {
    let families = kivact::platform::font_families();
    scroll(text(families.get().join("\n"))).style(style().size(320, 400))
}

fn main() -> kivact::Result<()> {
    App::new("Fonts").run(font_list)
}
```

一覧のファミリー名は `style().font_family("…")` に渡せます。フォントをアプリに同梱するには、最初の画面の前に登録します: `App::new("…").theme(Theme::light().with_fonts([include_bytes!("../assets/Inter-Regular.ttf").as_slice()]))`。ファミリー名は、ファイル名ではなく、フォントの中に書かれた名前です。

## アプリの一時停止に対応する

`platform::on_lifecycle` は、セットアップで、アプリのライフサイクルイベント（`Suspended`・`Resumed`・`MemoryWarning`）のコールバックを登録します。コンポーネントが存在する間だけ有効で、そのコンポーネントのコンテキストで実行されます。どのイベントが届くかはプラットフォームによって異なります。メモリー警告が報告されるかどうかは、`platform::capabilities().memory_warnings` で分かります。

```rust,no_run
use kivact::platform::{self, LifecycleEvent};
use kivact::prelude::*;

#[component]
fn memory_status() -> impl Element {
    let warnings = signal(0usize);
    platform::on_lifecycle(move |event| {
        if event == LifecycleEvent::MemoryWarning {
            // Drop caches you can rebuild.
            warnings.update(|count| *count += 1);
        }
    });
    text(move || format!("Memory warnings: {}", warnings.get()))
}

fn main() -> kivact::Result<()> {
    App::new("Lifecycle").run(memory_status)
}
```

ウィンドウが今描画できるかどうかは別の問題で、リアクティブな `platform::surface_active()` で読みます。サーフェスの喪失や非表示は、ライフサイクルイベントになりません。メモリー警告では、コールバックの前にウィンドウが使われていないテキストと画像のキャッシュをすでに解放しています。縮めるのは、自分のコードが持つキャッシュだけにしてください。

## ウィンドウの大きさを設定し、読み取る

最初の大きさと、利用者が縮められる最小の大きさは、`App` に設定します。値は論理ピクセルで、既定は 960 × 720 です。

```rust,no_run
use kivact::prelude::*;

fn app() -> impl Element {
    text("Resizable")
}

fn main() -> kivact::Result<()> {
    App::new("Editor")
        .window_size(1280, 800)
        .min_window_size(640, 480)
        .run(app)
}
```

大きさが 0・負・有限でない場合や、最小の大きさが開始時の大きさより大きい場合は、`run` がウィンドウを開かずにエラーを返します。ウィンドウの位置を指定する API は、Kivact にはありません。

**現在の大きさを読む**には `platform::window_size()` を使います。追跡付きの読み取りなので、これを読むスタイルやビューは、リサイズのたびに更新されます。CSS ならメディアクエリを使う場面の、レスポンシブなレイアウトに使えます。

```rust,test_harness
use kivact::platform;
use kivact::prelude::*;

#[component]
fn shell() -> impl Element {
    let narrow = memo(move || platform::window_size().get().width < 600.0);
    column(text(move || {
        if narrow.get() { "Narrow layout" } else { "Wide layout" }
    }))
}

fn main() -> kivact::Result<()> {
    App::new("Responsive").run(shell)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_layout_follows_the_window() {
        let screen = kivact::test::render(shell); // 800 x 600 by default
        screen.get_by_text("Wide layout");
        screen.resize(400.0, 600.0);
        screen.get_by_text("Narrow layout");
    }
}
```

比較は `memo` で包むと、ドラッグ中の 1 ピクセルごとではなく、答えが変わったときだけビューが更新されます。

**システムに大きさの変更を頼む**には `spawn(platform::request_window_size(640, 480))` を使います。大きさは、設定した最小値に切り上げられます。これは依頼なので、システムが断ることもあり、その場合 future は `Platform` エラーで完了します。枠なしの全画面表示には `spawn(platform::set_fullscreen(true))` を呼び、状態は `platform::fullscreen()` で読みます。

埋め込みのエディターでは、ホストがサイズを後から確定することがあります。その場合 future はホストの `set_size` を最大 2 秒待ち、ホストが要求どおりなら成功、別のサイズを選んだらそのサイズを名指す `Platform` エラーで失敗します。新しい要求は古い要求を取り消し（`ErrorKind::Cancelled`）、2 秒以内に答えがなければ `ErrorKind::Timeout` になります。どちらの場合もウィンドウのサイズは変わりません。

環境のそのほかの読み取りも同じ規則です（追跡付きで、セットアップ・ハンドラ・タスク・エフェクトから使えます）。

| 関数 | 返すもの |
|---|---|
| `scale_factor()` | 論理ピクセルあたりの物理ピクセル数。ピクセル単位のレンダラーに渡す大きさに掛けます |
| `reduced_motion()` | システムが動きを減らすよう求めているか |
| `safe_area()` | システムの UI が覆うかもしれない余白（デスクトップではゼロ） |
| `surface_active()` | ウィンドウが今描画できるか |
| `capabilities()` | プラットフォームが対応していること（タッチ、ペン、ソフトウェアキーボード、GPU など）。アプリの実行中は変わりません |

テストでは、`RenderOptions` が開始時の大きさ・倍率・ダークモード・動きを減らす設定を決め、`Screen::resize`・`set_scale`・`set_dark`・`set_reduced_motion`・`set_safe_area` で画面の実行中に変えられます。[アプリをテストする](testing.md#環境を設定する) を参照してください。

## アプリを終了する

`platform::app_handle()` は、どのスレッドからでもアプリの run を終了できるハンドルを返します。`App::handle()` は run の前に同じハンドルを返します。`close()` は、main window の閉じるボタンと同じように終了を求めます。dismiss ではありません。

```rust,no_run
use kivact::platform;
use kivact::prelude::*;

fn app() -> impl Element {
    button("Quit").on_press(|| platform::app_handle().close())
}
```

`close` はすぐに返ります。キューに積んだ action は最大 3 秒まで流れ、アプリの owner は破棄され、`App::run` が `Ok(())` を返します。ハンドルは 1 回の run に属し、run が終わった後の `close` は何もしません。埋め込みのアプリでは、`close` は `ErrorKind::Unsupported` を報告します。代わりに `Embedded` ハンドルを drop してください。[コードからアプリを終了する](windows.md#コードからアプリを終了する) を参照してください。

## 呼び出したウィンドウを問い合わせる

環境の読み取りとサービスは、呼び出した owner のウィンドウを対象にします。main window ではありません。`window_size`・`scale_factor`・`is_fullscreen`・`safe_area`・`keyboard_inset`・`theme_hint`・`is_surface_active`・`is_motion_reduced`・`pointer_settings` と、`request_window_size`・`set_fullscreen`・`set_window_visible`・`focus_window`・ファイルダイアログ（ダイアログの親）です。ハンドラーやコールバックは、実行されるウィンドウではなく、作られたウィンドウに属します。そのウィンドウの content の中で作ってください。

`platform::focus_window()` は、呼び出した owner のウィンドウを前面に出し、キーボードのフォーカスを与えます。最小化したウィンドウは元に戻ります。

```rust,no_run
use kivact::platform;
use kivact::prelude::*;

#[component]
fn settings() -> impl Element {
    button("Bring this window to the front").on_press(|| {
        spawn(platform::focus_window());
    })
}
```

これは最善の努力です。Windows では taskbar の項目が点滅するだけのことがあり、Wayland ではウィンドウを前面に出す方法がありません。capability は不要です。埋め込みの editor では `ErrorKind::Unsupported` で失敗し、開いているウィンドウの binding に `true` を書き直しても前面に出ません。[ウィンドウを前面に出す](windows.md#ウィンドウを前面に出す) を参照してください。

`platform::set_window_visible(false)` は、App を終了せずに、呼び出した owner のウィンドウを隠します。`set_window_visible(true)` で同じウィンドウをもう一度表示します。隠れている間も、タスク、タイマー、自分で起動したスレッドは動き続けます。閉じるボタンで App を終了せずに main window を隠すには、close request でウィンドウを残して隠します。

```rust,no_run
use kivact::platform;
use kivact::prelude::*;

#[component]
fn app() -> impl Element {
    platform::on_close_request(|| {
        spawn(platform::set_window_visible(false));
        Handled::Yes
    });
    text("Closing this window hides it")
}
```

root の setup で `false` を渡して呼ぶと、ウィンドウを表示せずに起動します。別のスレッドから表示するには、ウィンドウの中で `task::remote_trigger()` を作り、それを track する effect から `set_window_visible(true)` を呼び、ワーカー側で `notify()` を呼びます。変わるのは呼び出したウィンドウだけです。`window(..)` で宣言したウィンドウは、それぞれの `open` signal に従います。埋め込みエディターでは `ErrorKind::Unsupported` で失敗します。表示と非表示はホストが決めるためです。

## 関連項目

- [コンポーネントから非同期処理を実行する](async-and-tasks.md): future、`spawn`、`blocking`。
- [アプリをテストする](testing.md): テストでのクリップボード、ダイアログ、パスのスクリプト化。
- [値と要素をアニメーションさせる](animation.md): `reduced_motion` の実際の使い方。
- API リファレンス: `cargo doc -p kivact --open` を実行し、`kivact::platform` を開いてください。
