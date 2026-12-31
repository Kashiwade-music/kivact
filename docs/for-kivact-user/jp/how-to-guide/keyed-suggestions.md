# キー付きの候補を選ぶ

[English](../../en/how-to-guide/keyed-suggestions.md)

`kivact::ui::combobox(items, selected)` は `Option<K>` の単一選択または `Vec<K>` の複数選択を編集します。`.label(..)` は入力欄のアクセシブルな名前です。入力すると候補のラベルを絞り、矢印キーで有効な候補を移動し、Enter で選びます。Escape は選択値を変えずに閉じます。通常のテキスト編集キーは入力欄を編集します。

```rust,no_run
use kivact::prelude::*;
use kivact::ui::{combobox, ComboboxLayout, SelectPresentation};

#[component]
fn pickers() -> impl Element {
    let one = signal(None::<&str>);
    let many = signal(Vec::<&str>::new());
    let options = vec![ListItem::new("red", "Red"), ListItem::new("green", "Green")];
    column((
        combobox(options.clone(), many)
            .label("Colors")
            .layout(ComboboxLayout::chips())
            .exclude_selected(true),
        select(options, one).label("Color").presentation(SelectPresentation::Adaptive),
    ))
}
```

`ComboboxLayout::chips()` は選択済みのラベルと削除ボタンを表示します。入力欄が空のときの Backspace は最後の選択を削除し、削除ボタンにはフォーカスを移せます。`ComboboxLayout::Chips { removable: false, .. }` はボタンを出しません。`.exclude_selected(true)` は選択済みの候補を隠し、同じ選択値の上で tokenizer を作ります。選択中のキーに必要なラベルは候補の取得元が変わっても保持します。

`.query(binding)` は入力テキストを外部から制御し、`.free_text(true)` は候補を閉じたときも任意のテキストを保持します。キーによる選択と自由なテキストは別の値です。`ComboboxLayout::Inline` は、候補をポップアップではなく入力欄の下に常に表示します。`ComboboxLayout::trigger()` は、トリガーのポップアップの中で候補の上に入力欄を置きます。`ComboboxLayout::Field` の `toggle: false` は、候補を開くボタンを出しません。`.open(binding)` はポップアップの開閉を制御します。

`.search(|query| async move { ... })` は `kivact::Result<Vec<ListItem<K>>>` を返す非同期の候補を設定します。`.debounce(Duration)` は入力の待ち時間で、既定は 150 ms です。開いた直後は待たずに取得します。query の変更や閉じる操作で前の要求はキャンセルされます。`.filter(|query, label| ...)` はローカルな照合を置き換え、`.placeholder`、`.empty_text`、`.clearable` は入力欄を設定します。

select の `.presentation(SelectPresentation::BottomSheet)` はタッチ操作で下からの sheet を開きます。combobox では、`Field` と `Chips` のレイアウトの `presentation` に同じ値を渡します。`Adaptive` はホストのタッチ対応に従います。キーボードとマウスは入力欄に沿ったポップアップを使います。sheet も同じ選択値を編集し、閉じるとトリガーへフォーカスを戻します。

テーマには combobox の theme 変数と `ComboboxTheme` を設定します。recipe は `frame`、`input`、`start`、`action`、`surface`、`list`、`chip`、`remove`、`empty` です。行は `SelectTheme` が描きます。テーマ固有の見た目は `.variant(...)` で指定します。

トリガーの内容を独自にする場合は、`select` に `.value(view)` で値を示す view を渡します。select の表面、キー、recipe をそのまま使います。`.presentation(...)` はタッチ時の表面を選び、`.open(binding)` は表示状態を呼び出し側で管理します。検索と選択値の signal はその view の外で作り、ポップアップとドロワーを開き直しても保持します。

複数選択の UI 操作では、受理された追加、削除、全件削除を polite な live region で通知します。選択の書き込みが拒否された場合は通知しません。アプリケーションのメッセージカタログで `combobox.token_added`、`combobox.token_removed`、`combobox.all_removed` を上書きできます。
