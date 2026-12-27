//! What Performance shows under Advanced: this session's numbers, in tables.
use crate::says::{self, each, ms, n, playing};
use crate::ui::hint;
use gpui::{AnyElement, App, ClipboardItem, Div, FontWeight, IntoElement, SharedString, StyledText, Window, div, prelude::*, px};
use serde_json::Value;
use std::time::Duration;
use woke_ui::parts::look::*;
use woke_ui::parts::states::chip_button;
use woke_ui::places::word;

/// Today's greys of a table's heads and of what is said beside a name.
const HEAD: gpui::Rgba = c(0xa0aec0);
const WHERE: gpui::Rgba = c(0x718096);

fn name(v: &Value) -> SharedString { v.as_str().unwrap_or("").to_string().into() }
/// A heading with what its numbers mean, and what is under it.
fn section(title: &'static str, about: &str) -> Div {
    div().flex().flex_col().child(div().relative().flex().items_center().gap(px(8.)).mb(px(4.)).children(word(|| title)).child(title).children(hint(title, about)))
}
fn line() -> Div { div().flex().w_full().gap(px(12.)).px(px(6.)).py(px(2.)).border_b_1().border_color(ca(0xffffff, 0.05)) }
/// A row: its name, then its figures in columns of one width.
fn row(first: SharedString, figures: impl IntoIterator<Item = String>, wide: f32) -> Div {
    line().child(div().relative().flex_1().min_w_0().children(word(|| first.clone())).child(first)).children(figures.into_iter().map(|t| div().flex_none().w(woke_ui::look::wide(wide)).text_right().whitespace_nowrap().child(t)))
}
fn head(first: &'static str, all: &[&str], wide: f32) -> Div { row(first.into(), all.iter().map(|t| t.to_string()), wide).text_color(HEAD) }

/// `p`: what `perf-stats` says.
pub fn numbers(p: &Value, w: &mut Window, cx: &mut App) -> AnyElement {
    let report = says::report(p);
    // "Copied", for a moment.
    let copied = w.use_keyed_state("report-copied", cx, |_, _| 0u32);
    let (says, state, text) = (if *copied.read(cx) > 0 { "Copied" } else { "Copy report" }, copied, report.clone());
    let copy = chip_button("own.report-copy", false).text_color(GOLD_HI).children(word(|| says)).child(says).on_click(move |_, _, cx| {
        cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
        state.update(cx, |n, cx| {
            *n += 1;
            cx.notify();
            cx.spawn(async move |this, cx| { cx.background_executor().timer(Duration::from_millis(1500)).await; let _ = this.update(cx, |n, cx| { *n -= 1; cx.notify() }); }).detach();
        });
    });
    let mut marks: Vec<&Value> = each(&p["marks"]).iter().collect();
    marks.sort_by(|a, b| n(&a["ms"]).total_cmp(&n(&b["ms"])));
    let mut timings: Vec<&Value> = each(&p["timings"]).iter().collect();
    timings.sort_by_key(|t| name(&t["name"]).to_lowercase());

    let start = section("Startup", "Milliseconds after the app was launched.").children(marks.into_iter().map(|m| {
        line().child(div().relative().flex_1().min_w_0().children(word(|| name(&m["name"]))).child(name(&m["name"]))).child(div().flex_none().text_color(WHERE).child("app")).child(div().flex_none().w(woke_ui::look::wide(48.)).text_right().child(ms(&m["ms"])))
    }));
    let times = section("Timings", "Milliseconds. \"p95\" is the slowest of the usual cases (95th percentile of the last 50).").child(head("What", &["times", "last", "median", "p95", "max"], 52.))
        .when(timings.is_empty(), |d| d.child(line().text_color(DIM).child("Nothing measured yet. Price check an item or use a tool, then come back.")))
        .children(timings.into_iter().map(|t| row(name(&t["name"]), std::iter::once(n(&t["count"]).to_string()).chain(["last", "median", "p95", "max"].map(|k| ms(&t[k]))), 52.)));
    let load = section("CPU and memory", "Sampled every 15 seconds, summed over the app's processes.\n- **CPU**: percent of the whole processor.\n- **Memory**: private memory.");
    let samples = each(&p["processes"]);
    let load = match samples.last() {
        None => load.child(div().text_color(DIM).child("First sample comes 15 seconds after launch.")),
        Some(last) => {
            let cpu = playing(p).map_or("–".into(), |c| c.to_string());
            let before = "While playing (game focused): ";
            let bold = before.len()..before.len() + cpu.len();
            let now = format!("{before}{cpu}% CPU on average over the last {} min. Now: {}% CPU, {} MB.", (samples.len() as f64 * 15. / 60.).round().max(1.), n(&last["cpuPercent"]), n(&last["memoryMb"]));
            load.child(div().mb(px(4.)).child(StyledText::new(now).with_highlights([(bold, FontWeight::BOLD.into())])))
                .children(says::trend(p).map(|t| div().mb(px(4.)).child(format!("{t}."))))
                .child(head("Process", &["CPU %", "MB"], 60.))
                .children(each(&last["byType"]).iter().map(|t| row(name(&t["type"]), [n(&t["cpuPercent"]).to_string(), n(&t["memoryMb"]).to_string()], 60.)))
        }
    };
    div().relative().flex().flex_col().gap(px(16.)).mt(px(-14.)).w_full().max_w(woke_ui::look::wide(672.)).px(px(8.)).body(MD).text_color(FG).children(word(|| format!("text {report}")))
        .child(div().flex().items_center().gap(px(8.)).child(div().relative().flex_1().flex().items_center().gap(px(8.)).text_color(DIM).children(word(|| "This session")).child("This session").children(hint("own.report-hint", "Timings from this session.\n- Updates every few seconds while this page is open.\n- To share the numbers, press **Copy report** and paste them."))).child(copy))
        .child(start).child(times).child(load).into_any_element()
}
