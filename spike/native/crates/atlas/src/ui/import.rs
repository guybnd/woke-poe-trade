//! The box an atlas tree comes in by: a link, a guide's text, a strategy code, or pictures of the
//! game's tree, pasted, dropped or picked (AtlasWindow.vue's import and ShotTray.vue).
use super::bits::{plural, shown};
use super::tree::primary;
use crate::feature::{Atlas, Do, How, Shot};
use gpui::{AnyElement, App, ClipboardEntry, Context, Entity, ExternalPaths, IntoElement, PathPromptOptions, Render, RenderImage, SharedString, Window, div, prelude::*, px, relative};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use woke_base::text::trim;
use woke_feature::Handle;
use woke_ui::look::tall;
use woke_ui::parts::choose::choose;
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::popup::Popups;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, FieldEvent, Paste, well};
use woke_ui::widgets::{button, tip};

const LIKE: &str = "An atlas tree link, a guide's text (tree link, Threads, currency, regex), a strategy code, or a pasted screenshot of the atlas tree";
/// Of a small picture, twice as big as it's drawn at 100%.
const THUMB: (u32, u32) = (224, 126);
/// Files that are pictures; those the reader can't open say so.
const PICTURES: [&str; 7] = ["png", "jpg", "jpeg", "webp", "gif", "bmp", "avif"];
static NEXT: AtomicU32 = AtomicU32::new(1);

/// `lost`: the file couldn't be read.
struct Picture { id: u32, name: SharedString, small: Option<Arc<RenderImage>>, lost: bool }
pub struct ImportBox { feature: Handle<Atlas>, popups: Entity<Popups>, text: Entity<Field>, name: Entity<Field>, into: String, pictures: Vec<Picture> }

/// Shrunk to fill its room, blue first, as a window's picture wants it.
fn small(data: &[u8]) -> Option<image::RgbaImage> {
    let mut i = image::load_from_memory(data).ok()?.resize_to_fill(THUMB.0, THUMB.1, image::imageops::FilterType::Triangle).to_rgba8();
    for p in i.chunks_exact_mut(4) { p.swap(0, 2) }
    Some(i)
}
/// A copied picture can come as a bitmap, which the reader doesn't open.
fn readable(data: Vec<u8>) -> Vec<u8> {
    if !data.starts_with(b"BM") { return data }
    let mut out = std::io::Cursor::new(vec![]);
    match image::load_from_memory(&data) { Ok(i) if i.to_rgb8().write_to(&mut out, image::ImageFormat::Png).is_ok() => out.into_inner(), _ => data }
}
fn is_picture(p: &std::path::Path) -> bool { p.extension().and_then(|e| e.to_str()).is_some_and(|e| PICTURES.contains(&e.to_ascii_lowercase().as_str())) }

impl ImportBox {
    /// `into`: the folder what comes goes in.
    pub fn new(feature: Handle<Atlas>, into: String, popups: Entity<Popups>, w: &mut Window, cx: &mut Context<Self>) -> ImportBox {
        woke_window::follow(&feature, cx);
        let (text, name) = (cx.new(|cx| Field::lines(LIKE, w, cx)), cx.new(|cx| Field::new("Name", w, cx)));
        cx.subscribe(&text, |_, _, e, cx| if matches!(e, FieldEvent::Changed) { cx.notify() }).detach();
        cx.subscribe(&name, |this, _, e, cx| if matches!(e, FieldEvent::Submit) { this.import(cx) }).detach();
        w.focus(&gpui::Focusable::focus_handle(text.read(cx), cx), cx);
        cx.on_release(|this, cx| { for i in this.pictures.drain(..).filter_map(|p| p.small) { cx.drop_image(i, None) } this.feature.act(Do::ImportOver) }).detach();
        ImportBox { feature, popups, text, name, into, pictures: vec![] }
    }
    fn import(&mut self, cx: &mut Context<Self>) {
        self.feature.act(Do::Import { text: self.text.read(cx).text().into(), name: self.name.read(cx).text().into(), into: self.into.clone() })
    }
    /// One more picture. `read`: its bytes, off this thread.
    fn add(&mut self, name: String, read: impl FnOnce() -> Option<Vec<u8>> + Send + 'static, cx: &mut Context<Self>) {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        self.pictures.push(Picture { id, name: name.into(), small: None, lost: false });
        let made = cx.background_executor().spawn(async move { read().map(readable).map(|d| { let i = small(&d); (Arc::new(d), i) }) });
        cx.spawn(async move |this, cx| {
            let made = made.await;
            let _ = this.update(cx, |this, cx| {
                // Taken out meanwhile.
                let Some(p) = this.pictures.iter_mut().find(|p| p.id == id) else { return };
                match made { Some((data, i)) => { p.small = i.map(shown); this.feature.act(Do::Shot(id, data)) } None => p.lost = true }
                cx.notify()
            });
        }).detach();
        cx.notify()
    }
    fn files(&mut self, all: &[PathBuf], cx: &mut Context<Self>) -> bool {
        let mut any = false;
        for p in all.iter().filter(|p| is_picture(p) && woke_made_up::may(p)) {
            let (path, name) = (p.clone(), p.file_name().map_or("Screenshot".into(), |n| n.to_string_lossy().into_owned()));
            self.add(name, move || std::fs::read(path).ok(), cx);
            any = true;
        }
        any
    }
    fn paste(&mut self, cx: &mut Context<Self>) {
        let Some(c) = cx.read_from_clipboard() else { return };
        // Text with a picture, copied from a page or a document: the text.
        if c.text().is_some_and(|t| !t.is_empty()) { return }
        let mut any = false;
        for e in c.into_entries() {
            match e {
                ClipboardEntry::Image(i) => { any = true; self.add("Pasted screenshot".into(), move || Some(i.bytes), cx) }
                ClipboardEntry::ExternalPaths(p) => any |= self.files(p.paths(), cx),
                ClipboardEntry::String(_) => {}
            }
        }
        if any { cx.stop_propagation() }
    }
    fn pick(&mut self, cx: &mut Context<Self>) {
        let asked = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: true, prompt: Some("Screenshots of the atlas tree".into()) });
        cx.spawn(async move |this, cx| if let Ok(Ok(Some(all))) = asked.await { let _ = this.update(cx, |this, cx| { this.files(&all, cx); }); }).detach();
    }
    fn drop_picture(&mut self, id: u32, cx: &mut Context<Self>) {
        if let Some(i) = self.pictures.iter().position(|p| p.id == id) && let Some(old) = self.pictures.remove(i).small { cx.drop_image(old, None) }
        self.feature.act(Do::DropShot(id));
        cx.notify()
    }
    fn picture(&self, p: &Picture, shot: Option<&Shot>, cx: &mut Context<Self>) -> AnyElement {
        let how = if p.lost { How::Failed } else { shot.map_or(How::Reading, |s| s.how) };
        let (says, ink) = match how {
            How::Reading => ("Reading…".into(), FAINT), How::NoTree => ("No atlas tree".into(), DOWN), How::Format => ("PNG or JPEG only".into(), DOWN), How::TooBig => ("Too big".into(), DOWN), How::Failed => ("Couldn't read".into(), DOWN),
            How::Read => { let s = shot.expect("it was read"); (if s.new == s.own { plural(s.own, "passive") } else { format!("{} new of {}", s.new, s.own) }, UP) }
        };
        let id = p.id;
        div().placed(("shot", id)).relative().flex().flex_col().w(relative(0.32)).border_1().border_color(LINE).rounded(px(2.)).overflow_hidden().bg(c(0))
            .child(div().w_full().h(px(58.)).when(ink == DOWN, |d| d.opacity(0.4)).children(p.small.clone().map(|i| gpui::img(i).size_full().object_fit(gpui::ObjectFit::Cover))))
            .child(div().id("said").px(px(4.)).py(px(1.)).truncate().body(XS).text_color(ink).bg(PANEL_2).border_t_1().border_color(LINE).child(says.clone()).tooltip(tip(format!("{}: {says}", p.name))))
            .child(div().placed("shot-remove").absolute().top(px(2.)).right(px(2.)).size(px(16.)).flex().items_center().justify_center().rounded(px(2.)).bg(ca(0, 0.65)).cursor_pointer().reach_row().child(icon('\u{f00d}', XS)).tooltip(tip(format!("Remove {}", p.name))).on_click(cx.listener(move |this, _, _, cx| this.drop_picture(id, cx))))
            .into_any_element()
    }
}

impl Render for ImportBox {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let out = div().placed("import-box").flex().flex_col().gap(px(4.)).w_full();
        let Some(s) = self.feature.state().filter(|s| !s.poe2) else { return out };
        let i = &s.import;
        let reading = self.pictures.iter().any(|p| !p.lost && i.shots.iter().find(|x| x.id == p.id).is_none_or(|x| x.how == How::Reading));
        let label = if reading { "Reading…".into() } else if i.passives > 0 { format!("Import {}", plural(i.passives, "passive")) } else { "Import".to_string() };
        let off = i.busy || reading || trim(self.text.read(cx).text()).is_empty() && i.passives == 0;
        let folders: Vec<(String, SharedString)> = std::iter::once((String::new(), "The top".into())).chain(s.library.all_folders().into_iter().map(|f| { let says = f.split('/').collect::<Vec<_>>().join(" › "); (f, says.into()) })).collect();
        let me = cx.weak_entity();
        let into = choose("import-into", &self.into, folders, &self.popups, on(move |f: String, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |t, cx| { t.into = f; cx.notify() }); })).flex_1().min_w_0().h(tall(24.));
        let pictures: Vec<_> = self.pictures.iter().map(|p| self.picture(p, i.shots.iter().find(|x| x.id == p.id), cx)).collect();
        let small = |t: String, ink: gpui::Rgba| div().body(SM).text_color(ink).child(t);
        let over = s.tree.as_ref().filter(|m| i.passives > m.points).map(|m| small(format!("Over {} points", m.points), DOWN).into_any_element());
        let said = if i.guessed > 0 { Some(div().id("guessed").child(small(format!("{} guessed", i.guessed), FAINT)).tooltip(tip("Passives on the shortest path to lit ones no line showed: under the bottom bar, off the picture, or next to the start")).into_any_element()) }
            else if !self.pictures.is_empty() && s.tree.is_none() { Some(small("Loading the atlas tree…".into(), FAINT).into_any_element()) } else { None };
        let to = self.text.clone();
        let (text, name) = (self.text.read(cx).is_focused(w), self.name.read(cx).is_focused(w));
        out.capture_action(cx.listener(|this, _: &Paste, w, cx| if this.text.read(cx).is_focused(w) { this.paste(cx) })).on_drop(cx.listener(|this, p: &ExternalPaths, _, cx| { this.files(p.paths(), cx); }))
            .child(well(text).placed("import-text").w_full().h(tall(84.)).overflow_y_scroll().cursor_text().px(px(8.)).py(px(5.)).line_height(tall(18.)).on_mouse_down(gpui::MouseButton::Left, move |_, w, cx| { w.prevent_default(); let f = gpui::Focusable::focus_handle(to.read(cx), cx); if !f.is_focused(w) { w.focus(&f, cx) } }).child(self.text.clone()))
            .children((!pictures.is_empty()).then(|| div().flex().flex_wrap().gap(px(4.)).children(pictures)))
            .child(div().flex().flex_wrap().items_center().gap(px(6.)).child(button("screenshots").reach().h(tall(22.)).gap(px(5.)).child(icon('\u{f03e}', XS)).child("Screenshots…").on_click(cx.listener(|this, _, _, cx| this.pick(cx)))).children(over).children(said))
            .child(well(name).placed("import-name").flex().items_center().h(tall(24.)).px(px(8.)).child(div().flex_1().min_w_0().child(self.name.clone())))
            .child(div().flex().items_center().gap(px(6.)).child(small("Into".into(), FAINT)).child(into).child(primary("import-go").h(tall(24.)).when(off, |d| d.opacity(0.5).cursor_default()).child(label).on_click(cx.listener(move |this, _, _, cx| if !off { this.import(cx) }))))
            .children(i.error.clone().map(|e| div().placed("import-bad").body(SM).text_color(DOWN).child(e)))
    }
}
