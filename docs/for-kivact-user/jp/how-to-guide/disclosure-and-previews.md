# アコーディオンとプレビュー

[English](../../en/how-to-guide/disclosure-and-previews.md)

`disclosure_group` に `signal(None::<K>)` を渡すと単一選択、
`signal(Vec::<K>::new())` を渡すと複数選択になります。`DisclosureItem` にキー、
見出し、開くたびに内容を作る関数を渡します。展開状態は選択の binding だけが
保持します。見出しは Enter、Space、順方向と逆方向の Tab に対応し、
[APG Accordion](https://www.w3.org/WAI/ARIA/apg/patterns/accordion/) に従います。

```rust,no_run
use kivact::prelude::*;
use kivact::ui::{DisclosureItem, disclosure_group};

#[component]
fn sections() -> impl Element {
    disclosure_group(
        [
            DisclosureItem::new("overview", "Overview", || text("Project overview")),
            DisclosureItem::new("details", "Details", || text("Project details")),
        ],
        signal(Some("overview")),
    )
}
```

`disclosure(title, open, content)` は単独のパネルです。`.always_open(true)` は
構造として常に内容を開き、`.attach(trigger)` は見出しの代わりに
呼び出し側のトリガーを使います。`.title_content(view)` は、単独のパネルでも
`DisclosureItem` でも、見出しの文字の代わりにアイコンやバッジを含む表示を
出します。パネルの名前は title のままです。

`hover_card(factory).attach(trigger)` は theme の待ち時間後にプレビューを開き、
フォーカスでは直ちに開きます。プレビューに向かうポインターの移動は共有の
corridor が保護します。Escape と外側の押下は、現在の操作が終わるまで閉じます。
`placement`、`align`、`open_delay`、`close_delay` で調整し、`label` で操作可能な
プレビューに dialog 名を付けます。`focus_trigger` はフォーカスでの開閉、
`enabled` は利用可否を指定します。`default_open` は最初の訪問が終わるまで
初期表示を保ちます。明示した `open` binding が表示を決定します。ポインターとフォーカスは書き込みを
要求し、拒否された書き込みを尊重します。外部から閉じると現在の操作が
終わるまで開き直しません。
表示の状態は `.open(signal)` に渡した signal から読みます。

`dialog(title, open).kind(DialogKind::Drawer(edge))` は、指かペンでどこでもスワイプ
できます。`.drag_handle(true)` は、マウスでも引けるハンドルを付けます。端に向かって引き、距離または flick の閾値を超えると閉じます。
取り消すと元の位置に戻ります。`InteractionPolicy.drawer` が閾値、
`hover_card` がプレビューの時間を指定します。

`use_copy_feedback(duration)` はクリップボードへの書き込みと確認表示をまとめます。
ハンドラーで `copy.copy(text)` を呼び、表示には `copy.is_copied()` を読みます。
成功するたびに待ち時間が始まり直します。失敗は owner のエラーハンドラーへ届き、
確認表示を開始しません。owner を破棄すると処理とタイマーを取り消します。

Disclosure の recipe は `DisclosureRecipeState` を読みます。実際の入力と開閉状態に加えて、固定のグループ位置 `group`（`index`、`count`）を渡すため、グループの状態を保存せず区切り線を描けます。グループとパネルの variant は統合され、同じ型ではパネル側が優先されます。`DisclosureTheme` の `motion` 設定でテーマの transition を指定できます。未指定なら duration に基づく ease-out tween を使います。
