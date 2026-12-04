//! 気象庁防災情報XMLの電文を読み、概要を表示する例。
//!
//! ```sh
//! cargo run --example summary -- ../assets/sample_xmls/15_16_03_241226_VPWW55.xml
//! ```
//!
//! 気象警報・注意報（R06 を含む）の場合は、区域ごとの警報・注意報の種類と状態も表示します。

use jmaxml::{Body, Report};
use std::str::FromStr;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: summary <path/to/jma.xml>")?;
    let xml = std::fs::read_to_string(&path)?;
    let report = Report::from_str(&xml)?;

    println!("情報名称: {}", report.control.title);
    println!("編集官署: {}", report.control.editorial_office);
    println!("標題:     {}", report.head.title);
    println!("発表時刻: {}", report.head.report_date_time);
    println!("情報形態: {}", report.head.info_type);
    let headline = report.head.headline.text.trim();
    if !headline.is_empty() {
        println!("見出し:   {headline}");
    }

    match &report.body {
        Body::Meteorology(body) => {
            for warning in &body.warnings {
                println!("\n[{}]", warning.ty);
                for item in &warning.items {
                    let area = item.area.as_ref().map_or("(区域なし)", |a| a.name.as_str());
                    let kinds: Vec<String> = item
                        .kinds
                        .iter()
                        .filter_map(|k| {
                            let name = k.name.as_deref()?;
                            Some(match k.status.as_deref() {
                                Some(status) => format!("{name}({status})"),
                                None => name.to_string(),
                            })
                        })
                        .collect();
                    if !kinds.is_empty() {
                        println!("  {area}: {}", kinds.join("、"));
                    }
                }
            }
        }
        Body::Seismology(_) => println!("\n（地震・津波の電文）"),
        Body::Volcanology(_) => println!("\n（火山の電文）"),
    }
    Ok(())
}
