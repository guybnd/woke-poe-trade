//! The tooltip of a row in the listings: the item it is, whatever that is, and under it whose
//! it is. The row itself has little room for a name.
use super::by_name::bare_name;
use super::item_tip::{bare, bare_words, has_item_tip, inspect::wrap};
use gpui::{AnyView, App, Context, SharedString, Window, div, prelude::*, px};
use serde_json::Value;
use std::sync::Arc;
use woke_core::GameData;
use woke_ui::theme::*;

struct Sold { item: AnyView, by: SharedString }
impl Render for Sold {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().child(self.item.clone())
            .child(div().debug_selector(|| "tip-seller".into()).flex().justify_center().px(px(8.)).py(px(3.)).bg(TIP_BG).border_1().border_t_0().border_color(LINE).body(SM).text_color(LOWER)
                .relative().children(woke_ui::places::word(|| self.by.to_string())).child(self.by.clone()))
    }
}

/// `by`: the seller, and what else there is to say of the row.
pub(crate) fn listing_tip(data: Arc<GameData>, item: Arc<Value>, by: String) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |w, cx| {
        let of = item_of(&data, &item, w, cx);
        let view = cx.new(|_| Sold { item: of, by: by.clone().into() }).into();
        wrap(view, data.is_poe2(), cx)
    }
}

fn item_of(data: &Arc<GameData>, item: &Value, w: &mut Window, cx: &mut App) -> AnyView {
    if has_item_tip(data, item) { return bare(data, item, w, cx) }
    let text = |key: &str| item[key].as_str().filter(|t| !t.is_empty());
    let name = text("typeLine").or(text("baseType")).unwrap_or_default();
    // Its mods aren't known, and what it might be is never guessed.
    if item["identified"] == false {
        let frame = match item["frameType"].as_i64() { Some(1) => "magic", Some(2) => "rare", Some(3 | 9) => "unique", _ => "normal" };
        let level = item["ilvl"].as_i64().filter(|n| *n > 0).map(|n| vec![(format!("Item Level: {n}"), DIM)]);
        let mut said = vec![("Unidentified".to_owned(), DOWN)];
        if item["corrupted"] == true { said.push(("Corrupted".into(), DOWN)) }
        return bare_words(data.is_poe2(), frame, name, &level.into_iter().chain([said]).collect::<Vec<_>>(), w, cx);
    }
    bare_name(data, name, cx)
}
