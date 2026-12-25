//! The saved pages, `bookmarks` of Item info's entry in the settings.
use serde_json::{Value, json};
use woke_pages::desk::is_web;

#[derive(Clone, Debug, PartialEq)]
pub struct Bookmark { pub id: i64, pub name: String, pub url: String }
pub fn read(entry: &Value) -> Vec<Bookmark> {
    entry["bookmarks"].as_array().into_iter().flatten().filter_map(|b| Some(Bookmark { id: b["id"].as_i64()?, name: b["name"].as_str().unwrap_or_default().into(), url: b["url"].as_str()?.into() })).collect()
}
fn list(entry: &mut Value) -> &mut Vec<Value> {
    if !entry["bookmarks"].is_array() { entry["bookmarks"] = json!([]) }
    entry["bookmarks"].as_array_mut().expect("made just now")
}
/// Saves the page, or takes it out if it is there. Only a web page is ever saved.
pub fn toggle(entry: &mut Value, url: &str, title: &str) {
    if !is_web(url) { return }
    let list = list(entry);
    let had = list.len();
    list.retain(|b| b["url"] != url);
    if list.len() != had { return }
    let id = list.iter().filter_map(|b| b["id"].as_i64()).max().unwrap_or(0).max(0) + 1;
    let name = Some(title.trim()).filter(|t| !t.is_empty()).unwrap_or_else(|| host(url));
    list.push(json!({ "id": id, "name": name, "url": url }));
}
fn host(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |u| u.1);
    let host = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    let host = host.rsplit_once('@').map_or(host, |h| h.1);
    host.split(':').next().unwrap_or(host)
}
/// Where it stood, for `put`.
pub fn remove(entry: &mut Value, id: i64) { list(entry).retain(|b| b["id"] != id) }
/// Back where it was, unless its page was saved again since.
pub fn put(entry: &mut Value, at: usize, b: &Bookmark) {
    let list = list(entry);
    if list.iter().any(|o| o["url"] == b.url) { return }
    list.insert(at.min(list.len()), json!({ "id": b.id, "name": b.name, "url": b.url }));
}
/// Those with that text in the name or the address. One that is no web page (a file changed by hand) never shows.
pub fn found<'a>(list: &'a [Bookmark], typed: &str) -> Vec<&'a Bookmark> {
    let typed = typed.trim().to_lowercase();
    list.iter().filter(|b| is_web(&b.url) && (typed.is_empty() || b.name.to_lowercase().contains(&typed) || b.url.to_lowercase().contains(&typed))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    const FOSSIL: &str = "https://www.poewiki.net/wiki/Fossil";
    fn saved() -> Value { json!({ "bookmarks": [{ "id": 3, "name": "Fossils", "url": FOSSIL }] }) }
    #[test]
    fn saves_and_takes_out() {
        let mut e = saved();
        toggle(&mut e, "https://poedb.tw/us/Ring", " Ring ");
        assert_eq!(e["bookmarks"][1], json!({ "id": 4, "name": "Ring", "url": "https://poedb.tw/us/Ring" }));
        toggle(&mut e, FOSSIL, "Fossils");
        assert_eq!(e["bookmarks"].as_array().unwrap().len(), 1);
        for bad in ["file:///C:/x", "javascript:alert(1)", ""] { toggle(&mut e, bad, "x") }
        assert_eq!(e["bookmarks"].as_array().unwrap().len(), 1);
        let mut new = json!({});
        toggle(&mut new, "https://poedb.tw:443/us/Ring", "");
        assert_eq!(new["bookmarks"], json!([{ "id": 1, "name": "poedb.tw", "url": "https://poedb.tw:443/us/Ring" }]));
    }
    #[test]
    fn removed_and_back_in_its_place() {
        let mut e = saved();
        toggle(&mut e, "https://a.example/", "A");
        toggle(&mut e, "https://b.example/", "B");
        let was = e.clone();
        let b = read(&e)[1].clone();
        remove(&mut e, b.id);
        assert_eq!(read(&e).len(), 2);
        put(&mut e, 1, &b);
        assert_eq!(e, was);
        put(&mut e, 1, &b);
        assert_eq!(e, was, "not twice");
    }
    #[test]
    fn found_by_name_or_address() {
        let list = read(&json!({ "bookmarks": [{ "id": 3, "name": "Fossils", "url": FOSSIL }, { "id": 4, "name": "Bad", "url": "javascript:alert(1)" }] }));
        for (typed, n) in [("", 1), (" FOSS", 1), ("poewiki", 1), ("nope", 0), ("bad", 0)] { assert_eq!(found(&list, typed).len(), n, "{typed}") }
    }
}
