# jmaxml-rs

Parse Japan Meteorological Agency's XML Format files

[気象庁防災情報XMLフォーマット](https://xml.kishou.go.jp/)の電文を、型付きの Rust 構造体として読み込むライブラリです。気象庁が公開している XML スキーマからコード生成しています。

A library for reading JMA (Japan Meteorological Agency) disaster-prevention XML messages into typed Rust structs, generated from the official XML schema.

## Install

```toml
[dependencies]
jmaxml = "0.3"
```

## Usage

`Report` は `FromStr` を実装しています。電文の `Body` の名前空間から、気象・地震・火山のどれかを判別します。

`Report` implements `FromStr`. The body kind (meteorology / seismology / volcanology) is detected from the namespace of the `Body` element.

```rust,no_run
use jmaxml::{Body, Report};
use std::str::FromStr;

let xml = std::fs::read_to_string("VPWW55.xml")?;
let report = Report::from_str(&xml)?;

println!("{}", report.control.title);      // 気象警報・注意報（Ｒ０６）（大雨）
println!("{}", report.head.title);         // 宗谷地方大雨警報・注意報
println!("{}", report.head.headline.text); // 見出し文

if let Body::Meteorology(body) = &report.body {
    for warning in &body.warnings {
        for item in &warning.items {
            let area = item.area.as_ref().map(|a| a.name.as_str());
            let kinds: Vec<_> = item.kinds.iter().filter_map(|k| k.name.as_deref()).collect();
            println!("{area:?}: {kinds:?}");
        }
    }
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

### JSON

構造体は `serde` の `Serialize` / `Deserialize` を実装しているので、そのまま JSON にできます。JSON の TypeScript 型宣言は [`jmaxml-json-types`](../jmaxml-json-types/) にあります。

```rust,no_run
# use jmaxml::Report;
# use std::str::FromStr;
# let report = Report::from_str("")?;
let json = serde_json::to_string(&report)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Example

区域ごとの警報・注意報を一覧表示する例があります（R06 の新しい警報電文にも対応しています）。

```sh
cargo run --example summary -- ../assets/sample_xmls/15_16_03_241226_VPWW55.xml
```

```text
情報名称: 気象警報・注意報（Ｒ０６）（大雨）
編集官署: 稚内地方気象台
標題:     宗谷地方大雨警報・注意報
...
[気象警報・注意報（市町村等）]
  稚内市: レベル４大雨危険警報(発表)
  猿払村: レベル３大雨警報(継続)
```

## License

MIT OR Apache-2.0
