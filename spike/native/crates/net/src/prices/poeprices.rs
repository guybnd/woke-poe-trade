//! poeprices.info's guess for a PoE 1 rare.

use crate::client::Inner;
use crate::http::Request;
use crate::job::lock;
use crate::js;
use super::units::Rates;
use serde::Serialize;
use serde_json::{Value, json};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RarePrice {
    pub min: f64,
    pub max: f64,
    pub confidence: f64,
    /// "chaos" or "div".
    pub currency: &'static str,
    /// Mods and how much each counts, in percent.
    pub explanation: Vec<(String, f64)>,
}

/// The site reads plain item text: no "(10-20)" ranges, no "{ Prefix … }" lines.
pub fn plain_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut from = 0;
    for (at, _) in raw.match_indices('(') {
        if at < from || !raw[..at].ends_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        if let Some(end) = raw[at + 1..].find(')').filter(|n| *n > 0) {
            out.push_str(&raw[from..at]);
            from = at + 1 + end + 1;
        }
    }
    out.push_str(&raw[from..]);
    out.split_inclusive('\n').filter(|l| !(l.starts_with('{') && l.ends_with("}\n") && l.len() > 3)).collect()
}

fn query(item_text: &str, league: &str) -> String {
    let item = js::encode_uri_component(&js::base64(plain_text(item_text).as_bytes()));
    format!("i={item}&l={}&s=awakened-poe-trade", js::encode_uri_component(league))
}

/// The site's own page for this item.
pub fn external_link(item_text: &str, league: &str) -> String {
    format!("https://www.poeprices.info/api?{}&w=1", query(item_text, league))
}

/// `exalted`: an Exalted Orb in chaos, for an answer given in exalts.
pub fn read_answer(data: &Value, exalted: Option<f64>, rates: &Rates) -> Result<RarePrice, String> {
    let n = |key: &str| data.get(key).and_then(Value::as_f64).unwrap_or(0.0);
    let (mut min, mut max) = (n("min"), n("max"));
    let currency = match data.get("currency").and_then(Value::as_str) {
        Some("divine") => "div",
        Some("chaos") => "chaos",
        Some("exalt") => {
            let ex = exalted.ok_or("poeprices.info gave the price in Exalted Orbs.")?;
            let auto = rates.auto_currency(&[min * ex, max * ex]);
            (min, max) = (auto.min, auto.max);
            if auto.currency == "div" { "div" } else { "chaos" }
        }
        _ => return Err("poeprices.info gave the price in unknown currency.".into()),
    };
    let explanation = data.get("pred_explanation").and_then(Value::as_array).into_iter().flatten().filter_map(|e| {
        Some((e.get(0)?.as_str()?.to_string(), js::round(e.get(1)?.as_f64()? * 100.0)))
    });
    Ok(RarePrice { min, max, confidence: js::round(n("pred_confidence_score")), currency, explanation: explanation.collect() })
}

pub(crate) fn request(c: &Inner, item_text: &str, league: &str, exalted: Option<f64>, rates: &Rates) -> Result<RarePrice, String> {
    if c.options().poe2 {
        return Err("poeprices.info has no PoE 2 prices.".into());
    }
    // Held through the call, so two asking for one item send one request.
    let mut cache = lock(&c.poeprices);
    let key = query(item_text, league);
    if let Some(hit) = cache.get(&key, c.clock.now()) {
        return read_answer(&hit, exalted, rates);
    }
    let answer = c.transport.send(&Request::get("www.poeprices.info", format!("/api?{key}")))?;
    let data: Value = answer.json().map_err(|_| format!("{}, poeprices.info API is under load or down.", answer.status))?;
    if data.get("error") != Some(&json!(0)) {
        return Err(data.get("error_msg").and_then(Value::as_str).unwrap_or("").to_string());
    }
    let price = read_answer(&data, exalted, rates);
    cache.set(key, Arc::new(data), c.clock.now());
    price
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_text() {
        assert_eq!(plain_text("Item\n{ Prefix Modifier \"Ice\" }\n+45(40-49) to Cold (crafted)\nx{y}\n"), "Item\n+45 to Cold (crafted)\nx{y}\n");
    }

    #[test]
    fn answers() {
        let a = json!({ "currency": "divine", "min": 1.5, "max": 2, "pred_confidence_score": 71.6, "pred_explanation": [["Life", 0.314], ["Mana", -0.2]] });
        let p = read_answer(&a, None, &Rates::default()).unwrap();
        assert_eq!((p.min, p.max, p.confidence, p.currency), (1.5, 2.0, 72.0, "div"));
        assert_eq!(p.explanation, [("Life".to_string(), 31.0), ("Mana".to_string(), -20.0)]);
        let ex = json!({ "currency": "exalt", "min": 1, "max": 2 });
        assert_eq!(read_answer(&ex, None, &Rates::default()).unwrap_err(), "poeprices.info gave the price in Exalted Orbs.");
        assert_eq!(read_answer(&json!({ "currency": "x" }), None, &Rates::default()).unwrap_err(), "poeprices.info gave the price in unknown currency.");
    }
}
