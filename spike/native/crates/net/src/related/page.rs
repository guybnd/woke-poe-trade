//! An item's own pages: its search on the trade site, and the wiki.
use crate::{Client, js};
use serde_json::{Value, json};
use woke_core::GameData;
use woke_core::data::{BaseType, Namespace};

/// `everyone`: "Merchant Only" is off, so sellers to meet in person count too.
fn item_body(data: &GameData, info: &BaseType, foulborn: bool, everyone: bool) -> Value {
    // What only the exchange sells has no shop listings.
    let open = everyone || (info.exchangeable == Some(true) && info.trade_tag.as_ref().is_none_or(|t| t.is_empty()));
    let mut q = json!({ "status": { "option": if open { "available" } else { "securable" } } });
    let base = |name: &str| if name == "Map" { json!({ "option": name, "discriminator": "map" }) } else { name.into() };
    if info.namespace == Namespace::Unique {
        q["name"] = info.name.as_str().into();
        if let Some(b) = info.unique.as_ref().map(|u| u.base.as_str()) {
            let name = data.items_by_ref(Namespace::Item, b).and_then(|l| l.first().map(|b| b.name.clone()));
            q["type"] = base(name.as_deref().unwrap_or(b));
        }
        if !data.is_poe2() { q["filters"] = json!({ "misc_filters": { "filters": { "foulborn_item": { "option": foulborn.to_string() } } } }) }
    } else if let (Some(plain), Some(disc)) = (info.gem.as_ref().filter(|g| g.transfigured == Some(true)).and_then(|g| g.normal_variant.as_ref()), &info.trade_disc) {
        q["type"] = json!({ "option": plain, "discriminator": disc });
    } else {
        q["type"] = base(&info.name);
    }
    json!({ "query": q, "sort": { "price": "asc" } })
}
pub fn item_url(client: &Client, data: &GameData, league: &str, info: &BaseType, foulborn: bool, everyone: bool) -> String {
    crate::client::trade_link(&client.options(), league, &item_body(data, info, foulborn, everyone), None)
}

pub fn wiki_url(poe2: bool, ref_name: &str) -> String {
    // 3.30 maps copy as plain "Map", with no area: the wiki's list of maps.
    let page = if ref_name == "Map" && !poe2 { "List_of_maps" } else { ref_name };
    format!("https://www.{}.net/wiki/{}", if poe2 { "poe2wiki" } else { "poewiki" }, js::encode_uri_component(&page.replace(' ', "_")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use woke_core::Game;

    #[test]
    fn wiki_pages() {
        assert_eq!(wiki_url(false, "Atziri's Disfavour"), "https://www.poewiki.net/wiki/Atziri's_Disfavour");
        assert_eq!(wiki_url(false, "Map"), "https://www.poewiki.net/wiki/List_of_maps");
        assert_eq!(wiki_url(true, "Iron Rune"), "https://www.poe2wiki.net/wiki/Iron_Rune");
    }
    #[test]
    fn a_unique_asks_for_its_base() {
        let data = GameData::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public"), Game::Poe1).unwrap();
        let of = |ns, name: &str| item_body(&data, &data.items_by_ref(ns, name).unwrap()[0], false, false)["query"].clone();
        let hh = of(Namespace::Unique, "Headhunter");
        assert_eq!((hh["name"].as_str(), hh["type"].as_str(), hh["status"]["option"].as_str()), (Some("Headhunter"), Some("Leather Belt"), Some("securable")));
        assert_eq!(of(Namespace::Item, "Leather Belt")["type"], "Leather Belt");
    }
}
