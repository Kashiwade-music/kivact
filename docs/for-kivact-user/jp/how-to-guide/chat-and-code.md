# 会話とソースコードを表示する

[English](../../en/how-to-guide/chat-and-code.md)

どのキットのテーマでも、チャットとコードには `kivact::ui` を使います。
メッセージ、下書き、応答タスクはアプリが所有します。部品は意味付け、編集、
末尾への追従、クリップボードのフィードバックを担当します。

## 会話の末尾を追う

```rust,no_run
use kivact::prelude::*;
use kivact::ui::{chat_bubble, chat_composer, chat_message, chat_thread, ChatMessageStatus, ChatSender};

#[component]
fn conversation() -> impl Element {
    let draft = signal(String::new());
    let messages = signal(vec!["Welcome!".to_owned()]);
    let history = for_index(messages, |_, message| {
        chat_message(chat_bubble(text(message)))
            .author("Ada")
            .sender(ChatSender::Assistant)
            .time("10:42")
            .status(ChatMessageStatus::Read)
    });
    chat_thread(history)
        .name("Conversation")
        .composer(chat_composer(draft).on_submit(move |message| {
            messages.update(|items| items.push(message));
        }))
        .style(style().width(480).height(360))
}
```

`chat_thread` は `Role::Log` です。高さに上限を設けてください。読者が上に
スクロールするまでは追加内容に追従し、「Jump to latest」で追従を再開します。
`.start_button(true)` は最初のメッセージへ戻るボタンを加えます。
`.button_variant(..)` と `.button_size(..)` は 2 つのボタンの見た目を決めます。
過去の履歴を先頭に追加するときは `.history_revision(version)` を渡します。
これは履歴データの版で、先頭への追加と同じ更新で変更します。読者を末尾へ
移動させず、見ている内容の位置を保ちます。

アプリからログを動かすには、`interaction::use_chat_thread()` でハンドルを作り、
`.api(thread)` で渡します。ログの中の部品は `ui::use_chat_thread_context()` で
受け取れます。`thread.scroll_to_start()`、`scroll_to_end()`、`scroll_to_item(id)` で
移動します。項目は `chat_thread_item(id, content)` で作ります。
`can_scroll_to_start()`、`can_scroll_to_end()`、`visible_items()` は View で読める値、
`viewport_ref()` はスクロール領域の参照です。`.scroll_anchor(true)` を付けた項目
（普通は利用者が送ったもの）は、ログに加わると表示の先頭に来て、応答はその下に伸びます。

`chat_message(content)` は 1 つのメッセージを並べます。横に `.avatar(..)`、上に
`.author(..)` と `.header(..)`、下に `.time(..)`、`.status(..)`、`.footer(..)` を置きます。
内容は普通 1 つ以上の `chat_bubble(..)` ですが、どんな View でも使えます。
`.sender(..)` は参加者の役割で、会話のどちら側に置くかも決めます。
`.align(..)` を指定すると、そちらが優先されます。

`chat_bubble(content)` は文字列か View を受け取ります。`.reactions(..)` と `.actions(..)` は
吹き出しの縁に重なります（位置は `.reactions_side(..)` と `.reactions_align(..)`）。
`.group(..)` は、続いた吹き出しがひとまとまりであることをテーマに伝えます。
`.on_press(..)` を渡すと、吹き出しはキーボードでも操作できるボタンになります。

応答を待つ間は `typing_indicator()` を表示します。
`chat_thread.streaming(..)` でも履歴の後に同じ表示を置けます。
`.loading_top(..)` は過去の履歴の読み込み中を先頭に表示します。

## 下書きを送信する

Composer は空白を除去した空でない下書きを取り出し、signal を空にしてから
`on_submit` を呼びます。Enter は送信、Shift+Enter は改行です。IME の変換中の
Enter は送信前に IME が処理します。下書きの端で Up・Down を押すと送信済みの
文章を呼び出し、作成中だった下書きへ戻れます。`.history(false)` で無効にできます。

応答中は `.stop_shown(responding).on_stop(..)` を設定し、停止ハンドラーでアプリの
タスクを取り消します。`.disabled(..)` は入力と操作を無効にします。
ヘッダーの文脈、ヘッダーの操作、フッターの操作、送信操作、Drawer のスロットには
任意の View を置けます。`.status(..)` は `ComposerStatus::Error` または `Warning`
を受け取り、`.status_position(..)` で位置を選べます。

## ソースを選択・コピーする

```rust,no_run
use kivact::prelude::*;
use kivact::style::StyledRange;
use kivact::ui::{code_block, highlighter};

#[component]
fn snippet() -> impl Element {
    let code = signal("fn main() {}\n".to_owned());
    code_block(code)
        .title("main.rs")
        .language("Rust")
        .line_numbers(true)
        .wrap(true)
        .highlight(highlighter((), |_, line, inside_comment: &bool| {
            let comment = *inside_comment || line.starts_with("/*");
            let ranges = if comment {
                vec![StyledRange {
                    range: 0..line.len(),
                    style: style().color(color::TEXT_MUTED),
                }]
            } else {
                Vec::new()
            };
            (ranges, comment && !line.ends_with("*/"))
        }))
        .max_height(240)
}
```

ソースは読み取り専用の一つのネイティブ TextBox です。通常の編集用ショートカットで
選択、移動、コピーできます。コピーのボタンは現在のソース全体を書き込み、成功を
一時的に表示します。`.on_copy(..)` は操作の通知で、コピー自体は部品が行います。

`highlighter(content, f)` は `.highlight(..)` に `TextEditing::line_styles` と同じ契約を与えます。
純粋な関数に content、改行を含まない一行、前の行の解析状態を渡し、装飾する
バイト範囲と次の状態を返します。最初の状態は `Default` です。Rust のコードには、
テーマの構文の色で描く `.highlight(syntax_highlighter(rust_tokens))` をそのまま使えます。
ほかの言語では、独自のトークン関数かキットの関数を渡します。
`.language(..)` は表示用のラベルです。

`.line_numbers(..)`、`.start_line(..)`、`.wrap(..)`、`.highlight_lines(..)`、
`.added_lines(..)`、`.removed_lines(..)`、`.copy_button(..)` はリアクティブな値を受け取ります。
unified diff の文章には `diff_lines(text)` を使います。記号を除いたコードと、
追加・削除された行の番号を返します。

`.collapsible(true)` は、`.collapsible_threshold(..)` 行より長いブロックを折りたたみます。
`.open(binding)` を渡すと、アプリから開閉できます。`.collapsed_height(..)` を指定すると、
最初の数行を残し、その下に「Show more」のボタンを出します。`.icon(..)`、`.title(..)`、
`.actions(..)` はヘッダーに、`.footer(..)` はコードの下の行に入ります。タイトルも言語もない
ブロックにはヘッダーがなく、ボタンはコードの上に重なります。

## 見た目を変える

各部品の `.variant(value)` は `Look` を通してレシピへ渡されます。
`kivact::ui::theme` には `ChatThreadTheme`、`ChatMessageTheme`、
`TypingIndicatorTheme`、`ChatComposerTheme`、`CodeBlockTheme` のテーブルがあります。
レシピは Style を返し、スロットが内容を供給します。
`typing_indicator::PERIOD_MS_VAR` は入力中のアニメーションの周期、
`code_block::FONT_SIZE`、`code_block::LINE_HEIGHT`、`code_block::COPY_FEEDBACK_MS_VAR` は
コードの文字サイズ、行高、コピー成功の表示時間です。
レシピを置き換える場合も、エディターと行番号には同じ文字の寸法を使います。
