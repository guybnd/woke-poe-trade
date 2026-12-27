//! What the app measured or found, in words.
use gpui::Rgba;
use serde_json::Value;

pub fn hex(v: &Value) -> Rgba {
    let n = v.as_str().and_then(|h| h.strip_prefix('#')).and_then(|h| u32::from_str_radix(h, 16).ok()).unwrap_or(0);
    gpui::rgb(n)
}
/// `at`: milliseconds. The facts have the time.
pub fn ago(at: &Value, facts: &Value) -> String {
    let now = facts["now"].as_f64().unwrap_or_else(|| woke_base::time::now_ms() as f64);
    woke_net::prices::units::ago_phrase(at.as_f64(), now)
}

pub fn each(v: &Value) -> &[Value] { v.as_array().map_or(&[], |l| l) }
pub fn n(v: &Value) -> f64 { v.as_f64().unwrap_or(0.) }
fn one(n: f64) -> f64 { (n * 10.).round() / 10. }
pub fn ms(v: &Value) -> String { let n = n(v); if n >= 100. { format!("{}", n.round()) } else { format!("{n:.1}") } }
/// How much of the processor, while the game is in front.
pub fn playing(p: &Value) -> Option<f64> {
    let of: Vec<f64> = each(&p["processes"]).iter().filter(|s| s["gameFocused"] == true).map(|s| n(&s["cpuPercent"])).collect();
    (!of.is_empty()).then(|| one(of.iter().sum::<f64>() / of.len() as f64))
}
/// One line for everyone. `p`: what `perf-stats` says.
pub fn health(p: &Value) -> String {
    let Some(last) = each(&p["processes"]).last() else { return "Measuring… the first reading comes 15 seconds after launch.".into() };
    let cpu = playing(p).unwrap_or_else(|| n(&last["cpuPercent"]));
    format!("Overlay using {cpu}% CPU {}, {} MB.{}", if playing(p).is_some() { "while you play" } else { "right now" }, n(&last["memoryMb"]), if cpu < 5. { " All good." } else { "" })
}
/// The light before it: green, yellow or red by how much of the processor it takes.
pub fn light(p: &Value) -> Rgba {
    let Some(last) = each(&p["processes"]).last() else { return gpui::rgb(0x718096) };
    match playing(p).unwrap_or_else(|| n(&last["cpuPercent"])) { c if c >= 15. => gpui::rgb(0xf56565), c if c >= 5. => gpui::rgb(0xecc94b), _ => gpui::rgb(0x48bb78) }
}
/// A slow climb over hours shows here: the samples only reach back 10 minutes.
pub fn trend(p: &Value) -> Option<String> {
    let [first, .., last] = each(&p["history"]) else { return None };
    Some(format!("Over this session ({} h): {} MB to {} MB", one((n(&last["at"]) - n(&first["at"])) / 3_600_000.), n(&first["memoryMb"]), n(&last["memoryMb"])))
}
pub fn report(p: &Value) -> String {
    let mut out = vec!["Poetools performance report".to_string(), String::new(), "Startup (ms after launch)".into()];
    out.extend(each(&p["marks"]).iter().map(|m| format!("  {}: {}", m["name"].as_str().unwrap_or(""), ms(&m["ms"]))));
    out.extend([String::new(), "Timings (ms): times / last / median / p95 / max".into()]);
    if each(&p["timings"]).is_empty() { out.push("  Nothing measured yet. Price check an item or use a tool, then come back.".into()) }
    out.extend(each(&p["timings"]).iter().map(|t| format!("  {}: {} / {} / {} / {} / {}", t["name"].as_str().unwrap_or(""), n(&t["count"]), ms(&t["last"]), ms(&t["median"]), ms(&t["p95"]), ms(&t["max"]))));
    if let Some(last) = each(&p["processes"]).last() {
        out.extend([String::new(), format!("CPU while playing: {}% avg; now {}%, {} MB", playing(p).map_or("-".into(), |c| c.to_string()), n(&last["cpuPercent"]), n(&last["memoryMb"]))]);
        out.extend(each(&last["byType"]).iter().map(|t| format!("  {}: {}% / {} MB", t["type"].as_str().unwrap_or(""), n(&t["cpuPercent"]), n(&t["memoryMb"]))));
    }
    out.extend(trend(p));
    out.join("\n")
}
