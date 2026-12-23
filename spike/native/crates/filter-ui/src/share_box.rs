//! Share a profile, or some of its parts, as a code or a file, or bring one in
//! (ShareBox.vue). Files go to and come from the app's own `shared` folder.
use crate::level;
use crate::look::*;
use crate::model::{Filter, FilterEvent};
use crate::pages::PageCx;
use crate::parts::bits::{Spot, ghost, icon_button, info};
use crate::parts::on;
use crate::parts::popup::{Entry, item, menu};
use crate::parts::tick::tick;
use crate::{move_log, store};
use gpui::{AnyElement, App, ClipboardItem, Context, Entity, Focusable, Subscription, Window, div, prelude::*, px, relative};
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;
use std::time::Duration;
use woke_loot::Ctx;
use woke_loot::compose::Config;
use woke_loot::doc::{Doc, serialize};
use woke_loot::presets::Presets;
use woke_loot::profiles::{Profiles, clean_name};
use woke_loot::share::{self, Page, Shared, page_of_key};
use woke_loot::{Str, validate};
use woke_ui::text_input::{Field, FieldEvent, well};
use woke_ui::widgets::{button, tip};

pub const EXT: &str = "wokefilter";
/// Each item's Loot section, by name.
pub type Cats = HashMap<String, String>;
const LOOT: [Page; 8] = [Page::Currency, Page::Fragments, Page::Cards, Page::Uniques, Page::Gems, Page::Maps, Page::Jewels, Page::League];

/// An imported code's own sections first.
fn cat_of(code: Option<&Shared>, cats: &Cats, n: &str) -> Option<String> {
    let own = code.and_then(|s| s.item_cats.as_ref()?.iter().find(|x| x.0 == n));
    own.map(|x| x.1.clone()).or_else(|| cats.get(n).cloned())
}
fn locks(c: &Config) -> Vec<String> {
    c.rest.get("priceTiers").and_then(|t| t["locks"].as_array()).into_iter().flatten().filter_map(|l| Some(l.as_str()?.to_string())).collect()
}
/// These parts of a filter, as a code.
pub fn code_of(cx: &Ctx, c: &Config, name: &str, parts: &[Page], cats: &Cats) -> String {
    let changes = parts.contains(&Page::Changes);
    let cat = |n: &str| cats.get(n).cloned();
    let mut item_cats: Vec<(String, String)> = c.presets.currency.items.iter().filter_map(|(n, _)| Some((n.to_string(), cat(n)?))).collect();
    item_cats.sort();
    share::encode(&Shared {
        edits: if changes { c.edits.clone() } else { vec![] },
        rules: if changes { c.rules.clone() } else { vec![] },
        presets: share::merge(cx, &Presets::read(&Value::Null, cx.game, false), &c.presets, parts, &cat, c.level),
        locks: if changes { locks(c) } else { vec![] },
        parts: Some(Page::ALL.iter().copied().filter(|p| parts.contains(p)).collect()),
        name: Some(name.to_string()),
        item_cats: Some(item_cats),
    }, cx.game)
}
/// Puts these parts of a code in place of the ones in `c`. `new`: into a
/// profile made for it.
pub fn put(cx: &Ctx, c: &mut Config, s: &Shared, parts: &[Page], cats: &Cats, level: usize, new: bool) {
    c.presets = share::merge(cx, &c.presets, &s.presets, parts, &|n| cat_of(Some(s), cats, n), level);
    // Loot pages without All loot: their switch comes along, or they'd do nothing.
    if new && !parts.contains(&Page::Loot) && parts.iter().any(|p| LOOT.contains(p)) { c.presets.currency.on = s.presets.currency.on }
    if !parts.contains(&Page::Changes) { return }
    // Fresh ids, so imported changes never collide with yours.
    let mut id = store::now();
    let mut next = || { id += 1.; id };
    c.edits = s.edits.iter().cloned().map(|mut e| { e.id = next(); e }).collect();
    c.rules = s.rules.iter().cloned().map(|mut r| { r.id = next(); r }).collect();
    if !s.locks.is_empty() || c.rest.contains_key("priceTiers") {
        let t = c.rest.entry("priceTiers").or_insert_with(|| json!({}));
        if let Some(m) = t.as_object_mut() { m.insert("locks".into(), json!(s.locks)); }
    }
}
pub fn unused_name(p: &Profiles, base: &str) -> String {
    let free = |n: &String| p.name_problem(n, None).is_none();
    let stem = Some(clean_name(base)).filter(|n| !n.is_empty()).unwrap_or_else(|| "Shared".into());
    let short: String = stem.chars().take(36).collect();
    std::iter::once(stem).chain((2..100).map(|i| format!("{short} {i}"))).find(free).unwrap_or_else(|| format!("Shared {}", store::now() % 1000.))
}
/// Items of a code that this filter doesn't have, on the ticked parts.
pub fn missing(s: &Shared, cats: &Cats, parts: &[Page]) -> Vec<String> {
    if cats.is_empty() { return vec![] }
    let mut out: Vec<String> = s.presets.currency.items.iter().map(|(n, _)| n.to_string())
        .filter(|n| !cats.contains_key(n) && parts.contains(&page_of_key(&cat_of(Some(s), cats, n).unwrap_or_default()))).collect();
    out.sort();
    out
}
fn missing_line(m: &[String]) -> String {
    format!("{} item{} in your filter and do nothing: {}{}", m.len(), if m.len() == 1 { " isn't" } else { "s aren't" }, m.iter().take(5).cloned().collect::<Vec<_>>().join(", "), if m.len() > 5 { "…" } else { "" })
}
/// The finished filter for players without Woke; an error is ready to show.
pub fn finished(doc: &Doc, name: &str, day: &str) -> Result<String, String> {
    if let Some(p) = validate::problems(doc).first() { return Err(format!("Not saved, the game would reject it: {p}")) }
    let sounds: BTreeSet<&Str> = doc.blocks().filter(|b| !b.disabled).flat_map(|b| &b.actions).filter(|a| a.key.starts_with("CustomAlertSound")).filter_map(|a| a.args.first()).collect();
    let mut header: Vec<Str> = vec![format!("# \"{name}\", exported from the Woke loot filter on {day}.").into(), "# Prices and tiers are as they were that day; this file does not update itself.".into()];
    let n = sounds.len();
    if n > 0 { header.push(format!("# {n} custom sound{} play only if the sound files are in the same folder.", if n == 1 { "" } else { "s" }).into()) }
    header.push("".into());
    Ok(serialize(doc, &header))
}

impl Filter {
    /// Brings parts of a shared filter in: as a new profile, or over the one in use.
    pub fn import(&mut self, s: &Shared, parts: &[Page], cats: &Cats, new: bool, cx: &mut Context<Self>) {
        let Some(job) = self.job() else { return };
        let (ctx, level) = (job.ctx(), self.cfg.level);
        if !new {
            let text = format!("Put {} part{} into {}", parts.len(), if parts.len() == 1 { "" } else { "s" }, self.profile_name(self.profiles.active()));
            return self.edit_saying(text, cx, |c| put(&ctx, c, s, parts, cats, level, false));
        }
        let name = unused_name(&self.profiles, s.name.as_deref().unwrap_or("Shared"));
        let id = self.profiles.add(&name, false);
        self.profiles.change(id, |c| put(&ctx, c, s, parts, cats, level, true));
        if self.switch_profile(id, cx) { cx.emit(FilterEvent::Toast(format!("Added {name} and switched to it").into())) }
    }
    /// Writes a file for others into the app's `shared` folder. `then` follows the path.
    pub fn save_shared(&self, name: String, text: impl FnOnce() -> Result<String, String> + Send + 'static, then: &'static str, cx: &mut Context<Self>) {
        let dir = self.disk().shared();
        let job = cx.background_spawn(async move {
            let (text, path) = (text()?, dir.join(name));
            std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&path, text)).map_err(|e| format!("Couldn't save the file: {e}"))?;
            Ok::<_, String>(path)
        });
        cx.spawn(async move |this, cx| {
            let said = match job.await { Ok(p) => format!("Saved to {}{then}", p.display()), Err(e) => e };
            let _ = this.update(cx, |_, cx| cx.emit(FilterEvent::Toast(said.into())));
        }).detach();
    }
}

struct Open { import: bool, field: Entity<Field>, _heard: Subscription, code: Option<Shared>, cats: Cats, counts: Vec<(Page, usize)>, picked: Vec<Page>, missing: Vec<String>, size: Option<usize>, copied: usize }
pub struct ShareBox { p: PageCx, open: Option<Open>, files: Spot }

impl ShareBox {
    pub fn new(p: PageCx) -> ShareBox { ShareBox { p, open: None, files: Spot::default() } }
    pub fn is_open(&self) -> bool { self.open.is_some() }
    pub fn close(&mut self, cx: &mut Context<Self>) { self.open = None; cx.notify() }
    pub fn start(&mut self, import: bool, window: &mut Window, cx: &mut Context<Self>) {
        let field = cx.new(|cx| Field::new("Paste a code (WOKEF1.…)", window, cx));
        let heard = cx.subscribe(&field, |this: &mut Self, _, e: &FieldEvent, cx| match e { FieldEvent::Submit => this.read(cx), FieldEvent::Changed => cx.notify(), _ => {} });
        let f = self.p.filter.read(cx);
        let mut cats = Cats::new();
        for r in f.built.iter().flat_map(|b| &b.rows) { cats.entry(r.name.to_string()).or_insert_with(|| r.cat.as_str().to_string()); }
        let c = &f.cfg;
        let counts = if import { vec![] } else { share::counts(&c.presets, f.game, &|n| cats.get(n).cloned(), c.edits.len() + c.rules.len() + locks(c).len()) };
        // What's set, and All loot always.
        let picked = counts.iter().filter(|(p, n)| *p == Page::Loot || *n > 0).map(|x| x.0).collect();
        if import { let h = field.read(cx).focus_handle(cx); window.focus(&h, cx) }
        self.open = Some(Open { import, field, _heard: heard, code: None, cats, counts, picked, missing: vec![], size: None, copied: 0 });
        cx.notify();
    }
    pub fn paste(&mut self, text: &str, cx: &mut Context<Self>) {
        let Some(o) = &self.open else { return };
        o.field.update(cx, |f, cx| f.set(text.trim().to_string(), cx));
        self.read(cx);
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let game = self.p.filter.read(cx).game;
        let Some(o) = &mut self.open else { return };
        let text = o.field.read(cx).text().trim().to_string();
        if text.is_empty() { return }
        match share::decode(&text, game) {
            Ok(s) => {
                o.counts = share::counts(&s.presets, game, &|n| cat_of(Some(&s), &o.cats, n), s.edits.len() + s.rules.len() + s.locks.len());
                o.picked = s.parts.clone().unwrap_or_else(|| Page::ALL.to_vec());
                o.missing = missing(&s, &o.cats, &o.picked);
                o.code = Some(s);
            }
            Err(e) => { o.code = None; self.p.filter.update(cx, |_, cx| cx.emit(FilterEvent::Toast(e.into()))) }
        }
        cx.notify();
    }
    fn tick(&mut self, p: Page, on: bool, cx: &mut Context<Self>) {
        let Some(o) = &mut self.open else { return };
        o.picked.retain(|x| *x != p);
        if on { o.picked.push(p) }
        o.size = None;
        if let Some(s) = &o.code { o.missing = missing(s, &o.cats, &o.picked) }
        cx.notify();
    }
    fn make(&mut self, cx: &App) -> Option<String> {
        let o = self.open.as_mut()?;
        let f = self.p.filter.read(cx);
        let text = code_of(&f.ctx()?, &f.cfg, &f.profile_name(f.profiles.active()), &o.picked, &o.cats);
        o.size = Some(text.len());
        Some(text)
    }
    fn copy(&mut self, cx: &mut Context<Self>) {
        let Some(text) = self.make(cx) else { return };
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        let Some(o) = &mut self.open else { return };
        o.copied += 1;
        let mine = o.copied;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(1500)).await;
            let _ = this.update(cx, |this, cx| if let Some(o) = this.open.as_mut().filter(|o| o.copied == mine) { o.copied = 0; cx.notify() });
        }).detach();
        cx.notify();
    }
    fn save_code(&mut self, cx: &mut Context<Self>) {
        let Some(text) = self.make(cx) else { return };
        self.p.filter.update(cx, |f, cx| f.save_shared(format!("{}.{EXT}", clean_name(&f.profile_name(f.profiles.active()))), move || Ok(text), "", cx));
        cx.notify();
    }
    fn save_filter(&mut self, cx: &mut Context<Self>) {
        self.p.filter.update(cx, |f, cx| {
            let Some(b) = f.built.clone() else { return };
            let name = f.profile_name(f.profiles.active());
            f.save_shared(format!("{}.filter", clean_name(&name)), move || finished(&b.doc, &name, &move_log::day_of(store::now())), ". It plays in game for anyone who puts it in their filter folder.", cx);
        });
    }
    fn bring(&mut self, new: bool, cx: &mut Context<Self>) {
        let Some(o) = self.open.take() else { return };
        if let Some(s) = &o.code { self.p.filter.update(cx, |f, cx| f.import(s, &o.picked, &o.cats, new, cx)) }
        cx.notify();
    }
    /// The shared filters in the app's own folder, to pick from.
    fn open_file(&mut self, cx: &mut Context<Self>) {
        let dir = self.p.filter.read(cx).disk().shared();
        let mut names: Vec<String> = std::fs::read_dir(&dir).into_iter().flatten().filter_map(|e| e.ok()?.file_name().into_string().ok()).filter(|n| n.ends_with(".wokefilter") || n.ends_with(".txt")).collect();
        names.sort();
        let (this, popups, names) = (cx.entity(), self.p.popups.clone(), Arc::new(names));
        self.p.popups.update(cx, |p, cx| p.toggle("share-files", self.files.under(), cx, move |_, _| {
            let mut out = vec![Entry::Head(if names.is_empty() { format!("No shared filters in {}", dir.display()) } else { "Open a shared loot filter".into() }.into())];
            out.extend(names.iter().map(|n| {
                let (this, path) = (this.clone(), dir.join(n));
                item(n.clone(), on(move |(), _: &mut Window, cx: &mut App| {
                    let text = std::fs::read_to_string(&path);
                    this.update(cx, |b, cx| match text {
                        Ok(t) => b.paste(&t, cx),
                        Err(e) => b.p.filter.update(cx, |_, cx| cx.emit(FilterEvent::Toast(format!("Couldn't open that file: {e}").into()))),
                    });
                })).sign('\u{f56f}').into()
            }));
            menu(&popups, out)
        }));
    }
    fn draw(&self, o: &Open, cx: &mut Context<Self>) -> AnyElement {
        let f = self.p.filter.read(cx);
        let name = f.profile_name(f.profiles.active());
        let (title, says) = if o.import { ("Import a shared filter".to_string(), "Paste a code from another Woke player, or open their file. Nothing changes until you pick where it goes.") }
            else { (format!("Share “{name}”"), "A code or file other Woke players can import. Folders, hotkeys and prices stay out.") };
        let head = div().flex().items_center().gap(px(8.)).child(div().text_color(DIM).child(icon(if o.import { '\u{f56f}' } else { '\u{f1e0}' }, SM))).child(div().label(SM).text_color(GOLD).child(title)).child(info("share-info", says)).child(div().flex_1())
            .child(icon_button("share-close", '\u{f00d}', "Close").on_click(cx.listener(|this, _, _, cx| this.close(cx))));
        let none = o.picked.is_empty();
        let input = o.import.then(|| {
            let blank = o.field.read(cx).text().trim().is_empty();
            let row = div().flex().items_center().gap(px(8.)).child(well(true).flex().items_center().flex_1().min_w_0().h(px(24.)).px(px(7.)).child(div().flex_1().min_w_0().overflow_hidden().child(o.field.clone())))
                .child(button("read").when(blank, |d| d.opacity(0.5)).child("Read").on_click(cx.listener(|this, _, _, cx| this.read(cx))))
                .child(ghost("open-file").relative().child(self.files.mark()).child(icon('\u{f07c}', XS)).child("Open file…").on_click(cx.listener(|this, _, _, cx| this.open_file(cx))));
            let what = o.code.as_ref().map(|s| { let n = s.parts.as_ref().map_or(Page::ALL.len(), Vec::len); div().num(XS).text_color(DIM).child(format!("{} · {n} part{}", s.name.as_ref().map_or("A shared filter".into(), |n| format!("Profile “{n}”")), if n == 1 { "" } else { "s" })) });
            div().flex().flex_col().gap(px(8.)).child(row).children(what)
        });
        let parts = (!o.import || o.code.is_some()).then(|| {
            let held = |p: Page| o.code.as_ref().and_then(|s| s.parts.as_ref()).is_none_or(|l| l.contains(&p));
            div().flex().flex_wrap().children(o.counts.iter().filter(|x| held(x.0)).map(|(p, n)| {
                let (p, lit) = (*p, o.picked.contains(p));
                div().id(p.label()).flex().items_center().gap(px(6.)).w(relative(0.5)).pr(px(14.)).py(px(1.)).num(SM).cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.tick(p, !lit, cx)))
                    .child(tick("tick", lit, Some({ let this = cx.entity(); on(move |v: bool, _: &mut Window, cx: &mut App| this.update(cx, |b, cx| b.tick(p, v, cx))) })))
                    .child(div().flex_1().min_w_0().truncate().child(p.label())).child(div().num(XS).text_color(FAINT).child(if *n > 0 { format!("{n} set") } else { "default".into() }))
            }).collect::<Vec<_>>())
        });
        let warn = (!o.missing.is_empty()).then(|| div().num(XS).text_color(WARN).child(missing_line(&o.missing)));
        let foot = if !o.import {
            Some(div().flex().flex_wrap().items_center().gap(px(8.))
                .child(button("copy").border_color(ACCENT).text_color(GOLD_HI).when(none, |d| d.opacity(0.5)).child(icon(if o.copied > 0 { '\u{f00c}' } else { '\u{f0c5}' }, XS)).child(div().pl(px(5.)).child(if o.copied > 0 { "Copied" } else { "Copy code" })).on_click(cx.listener(move |this, _, _, cx| if !none { this.copy(cx) })))
                .child(button("save-file").when(none, |d| d.opacity(0.5)).child(icon('\u{f0c7}', XS)).child(div().pl(px(5.)).child("Save file…")).on_click(cx.listener(move |this, _, _, cx| if !none { this.save_code(cx) })))
                .child(ghost("save-filter").child(icon('\u{f56e}', XS)).child("Save .filter…").tooltip(tip("The finished .filter as it is now, for players without Woke. Its prices stay as they are today, and it doesn't follow your later changes.")).on_click(cx.listener(|this, _, _, cx| this.save_filter(cx))))
                .children(o.size.map(|n| div().num(XS).text_color(FAINT).child(format!("{:.1} KB", n as f64 / 1024.)))))
        } else {
            o.code.is_some().then(|| div().flex().flex_wrap().items_center().gap(px(8.))
                .child(button("as-new").border_color(ACCENT).text_color(GOLD_HI).when(none, |d| d.opacity(0.5)).child("As a new profile").on_click(cx.listener(move |this, _, _, cx| if !none { this.bring(true, cx) })))
                .child(button("into").when(none, |d| d.opacity(0.5)).child(format!("Into “{name}”")).tooltip(tip("Each ticked part replaces yours; the rest stays. Undo works.")).on_click(cx.listener(move |this, _, _, cx| if !none { this.bring(false, cx) }))))
        };
        div().id("share-box").occlude().flex().flex_col().gap(px(8.)).w(px(544.)).px(px(10.)).py(px(8.)).bg(PANEL_SOLID).border_1().border_color(LINE_STRONG).rounded(px(3.)).num(SM).text_color(FG)
            .shadow(vec![shadow(0., 8., 24., 0., ca(0, 0.6), false)]).child(head).children(input).children(parts).children(warn).children(foot).into_any_element()
    }
}
impl Render for ShareBox {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shown = self.open.take();
        let drawn = shown.as_ref().map(|o| self.draw(o, cx));
        self.open = shown;
        div().children(drawn)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use woke_loot::currency::ItemEdit;
    use woke_loot::tuning::Game;
    fn cats() -> Cats { [("Chaos Orb", "orbs"), ("The Doctor", "cardcur")].map(|(a, b)| (a.to_string(), b.to_string())).into() }
    fn mine() -> Config {
        let mut c = Config::fresh(Game::Poe1);
        for n in ["Chaos Orb", "The Doctor", "Old Relic"] { c.presets.currency.items.insert(n.into(), ItemEdit { step: Some(5), ..ItemEdit::default() }); }
        c.rules = vec![crate::rules::new_rule(7., 1)];
        c
    }
    #[test]
    fn some_parts_to_a_friend_and_back() {
        let tables = tables();
        let ctx = tables.ctx(Default::default());
        let code = code_of(&ctx, &mine(), "Bossing", &[Page::Currency, Page::Changes], &cats());
        let s = share::decode(&code, Game::Poe1).unwrap();
        assert_eq!((s.name.as_deref(), s.rules.len()), (Some("Bossing"), 1));
        assert_eq!(s.presets.currency.items.iter().map(|x| x.0.to_string()).collect::<Vec<_>>(), ["Chaos Orb"]);
        let mut c = Config::fresh(Game::Poe1);
        put(&ctx, &mut c, &s, &[Page::Currency], &cats(), 1, false);
        assert!(c.presets.currency.items.contains_key("Chaos Orb") && c.rules.is_empty());
        put(&ctx, &mut c, &s, &[Page::Changes], &cats(), 1, false);
        assert!(c.rules.len() == 1 && c.rules[0].id != 7.);
        assert!(share::decode(&code, Game::Poe2).is_err());
    }
    #[test]
    fn names_and_missing_items() {
        let mut p = Profiles::read(json!({}), Game::Poe1);
        assert_eq!(unused_name(&p, "Boss/ing"), "Boss ing");
        p.add("Shared", false);
        assert_eq!(unused_name(&p, ""), "Shared 2");
        let s = Shared { edits: vec![], rules: vec![], presets: mine().presets, locks: vec![], parts: None, name: None, item_cats: None };
        assert_eq!(missing(&s, &cats(), Page::ALL), ["Old Relic"]);
        assert_eq!(missing_line(&["Old Relic".into()]), "1 item isn't in your filter and do nothing: Old Relic");
    }
    fn tables() -> woke_loot::GameTables { woke_loot::GameTables::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer"), Game::Poe1).unwrap() }
}
