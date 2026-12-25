//! "unid heavy belt": the uniques an unidentified one can be.
use super::*;
use crate::text::{letters_of, rank};
use woke_search_rows::Tip;

/// A base's uniques and the first one's picture; only bases with more than one.
struct Bases(Vec<(String, String, Vec<String>)>);
impl Bases {
    fn read(w: &World) -> Bases {
        let (mut at, mut out) = (HashMap::<String, usize>::new(), Vec::<(String, String, Vec<String>)>::new());
        for i in w.data.items("\"namespace\":\"UNIQUE\"", &[]) {
            let Some(base) = i.unique.map(|u| u.base).filter(|_| !i.ref_name.eq_ignore_ascii_case("INCOMPLETE")) else { continue };
            let n = *at.entry(base).or_insert_with_key(|b| { out.push((b.clone(), i.icon.clone(), vec![])); out.len() - 1 });
            if !out[n].2.contains(&i.ref_name) { out[n].2.push(i.ref_name) }
        }
        out.retain(|b| b.2.len() > 1);
        Bases(out)
    }
}
pub fn look_up(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let Some(base) = re!(r"(?i)^(?:unid(?:entified)?)\b\s*").find(typed.trim()).map(|m| typed.trim()[m.end()..].to_string()).filter(|b| letters_of(b) >= 3) else { return vec![] };
    let (all, wiki, cx) = (w.kept(Bases::read), Wiki::of(w), &ask.cx);
    let mut hits: Vec<_> = all.0.iter().filter_map(|b| Some((rank(&b.0, &base)?, b))).collect();
    hits.sort_by_key(|h| (h.0, h.1.0.encode_utf16().count()));
    // Why it can't be that one.
    let out = |name: &str| wiki.uniques.get(name).and_then(|u| if u.removed { Some("Not in the game any more") } else if u.no_drop { Some("Never drops") } else { None });
    hits.into_iter().take(3).map(|(_, (base, icon, names))| {
        let mut rows: Vec<Row> = names.iter().map(|n| { let r = Row::new(n).item(n).chaos(cx.price(n)); match out(n) { Some(why) => r.dim().note(why), None => r } }).collect();
        rows.sort_by(|a, b| a.dim.cmp(&b.dim).then_with(|| b.chaos.unwrap_or(0.).total_cmp(&a.chaos.unwrap_or(0.))));
        Card::new(format!("unid-base-{base}"), "Unidentified", format!("Unidentified {base}"), format!("{} uniques on this base", names.len()), icon).tip(Tip::of(base))
            .section(Section::line("Price check an unidentified one: the one its art looks like is listed first.")).section(Section::rows(rows).label("Can be"))
    }).collect()
}
