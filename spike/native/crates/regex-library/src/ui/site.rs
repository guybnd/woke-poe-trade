//! poe.re (poe2.re in PoE 2) beside the list, and what is built there saved into it.
use super::RegexWindow;
use super::form::{box_of, primary};
use crate::feature::Do;
use crate::site::{Built, folder, name, on_clipboard, script, suggested, url};
use gpui::{Context, Entity, Focusable as _, Subscription, Window, div, prelude::*, px};
use woke_base::text::trim;
use woke_ui::parts::bits::{ghost, icon_button};
use woke_ui::parts::look::*;
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::tip;
use woke_window::site::{self, Site};

pub(super) struct Page { site: Entity<Site>, poe2: bool, saves: Option<Saves>, _follows: Subscription }
/// What it built, on its way into the list.
struct Saves { text: String, name: Entity<Field>, folder: Entity<Field>, _heard: [Subscription; 2] }

/// The path of an address: "/maps".
fn path(url: &str) -> &str { url.split_once("://").map_or(url, |u| u.1).split_once('/').map_or("", |u| u.1) }

impl RegexWindow {
    pub(super) fn open_site(&mut self, cx: &mut Context<Self>) {
        if self.page.is_some() { return }
        let poe2 = self.at.poe2;
        let site = Site::new(crate::KIND, cx);
        site.update(cx, |s, cx| s.go(url(poe2), cx));
        let follows = cx.observe(&site, |_, _, cx| cx.notify());
        self.page = Some(Page { site, poe2, saves: None, _follows: follows });
        cx.notify();
    }
    /// Reads the page's own result box. Only when it has none any more is it what its
    /// Copy button just put on the clipboard.
    fn start_save(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = &self.page else { return };
        let (page, poe2) = (p.site.clone(), p.poe2);
        let said = page.update(cx, |s, cx| s.run(script(poe2), cx));
        cx.spawn_in(w, async move |this, cx| {
            let mut b = said.await.map(|v| Built::read(&v)).unwrap_or_default();
            let _ = this.update_in(cx, |this, w, cx| {
                // Shut, or another one, since.
                if this.page.as_ref().is_none_or(|p| p.site != page) { return }
                if b.path.is_empty() { b.path = path(page.read(cx).url()).into() }
                if !b.found { b.text = cx.read_from_clipboard().and_then(|c| c.text()).and_then(|t| on_clipboard(&t).map(Into::into)).unwrap_or_default() }
                if b.text.is_empty() { return this.feature.act(Do::Say(format!("Pick something on {} first: its search string is empty", name(poe2)))) }
                let mut field = |hint: &'static str, now: String| {
                    let f = cx.new(|cx| { let mut f = Field::new(hint, w, cx); f.set(now, cx); f });
                    let heard = cx.subscribe(&f, |this: &mut Self, _, e: &FieldEvent, cx| if matches!(e, FieldEvent::Submit) { this.save_built(cx) });
                    (f, heard)
                };
                let ((name, a), (folder, b_)) = (field("Name", suggested(&b.page, &b.path, poe2)), field("Category", folder(&b.path, poe2).into()));
                w.focus(&name.focus_handle(cx), cx);
                name.update(cx, Field::select_all_text);
                if let Some(p) = &mut this.page { p.saves = Some(Saves { text: b.text, name, folder, _heard: [a, b_] }) }
                cx.notify();
            });
        }).detach();
    }
    fn save_built(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.page.as_mut().and_then(|p| p.saves.take()) else { return };
        let is = |f: &Entity<Field>| trim(f.read(cx).text()).to_string();
        self.feature.act(Do::Save { name: is(&s.name), text: s.text.clone(), folder: is(&s.folder) });
        cx.notify();
    }
    /// Escape shuts the small form first. False: there was none.
    pub(super) fn drop_built(&mut self) -> bool { self.page.as_mut().is_some_and(|p| p.saves.take().is_some()) }
    pub(super) fn site(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Option<woke_window::Beside> {
        // The other game has a page of its own.
        if self.page.as_ref().is_some_and(|p| p.poe2 != self.at.poe2) { self.page = None }
        let p = self.page.as_ref()?;
        let ends = vec![
            primary("site-save", "Save to library", true).gap(px(5.)).tooltip(tip(format!("Save the string {} has built to your Regex library", name(p.poe2)))).on_click(cx.listener(|this, _, w, cx| this.start_save(w, cx))).into_any_element(),
            icon_button("site-close", '\u{f00d}', "Close").on_click(cx.listener(|this, _, _, cx| { this.page = None; cx.notify() })).into_any_element(),
        ];
        let form = p.saves.as_ref().map(|s| {
            let text = s.text.clone();
            div().placed("site-form").flex().flex_none().items_center().gap(px(6.)).px(px(12.)).py(px(6.)).bg(PANEL_2).border_b_1().border_color(LINE)
                .child(div().placed("built").flex_1().min_w(px(60.)).truncate().mono(SM).child(text.clone()).tooltip(tip(text)))
                .child(div().flex().flex_none().w(px(192.)).child(box_of("site-name", &s.name, false, w, cx))).child(div().flex().flex_none().w(px(128.)).child(box_of("site-folder", &s.folder, false, w, cx)))
                .child(primary("site-confirm", "Save", true).on_click(cx.listener(|this, _, _, cx| this.save_built(cx))))
                .child(ghost("site-cancel").child("Cancel").on_click(cx.listener(|this, _, _, cx| { this.drop_built(); cx.notify() })))
        });
        let view = div().flex().flex_col().flex_1().min_h_0().child(site::bar_as(&p.site, Some(name(p.poe2).into()), ends, cx)).children(form).child(div().flex_1().min_h_0().child(site::pane(&p.site, cx)));
        Some(woke_window::Beside { width: 0.6, tall: 0.8, view: view.into_any_element() })
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_path_of_an_address() {
        assert_eq!(["https://poe2.re/waystone?x=1", "https://poe.re/", "https://poe.re", ""].map(super::path), ["waystone?x=1", "", "", ""]);
    }
}
