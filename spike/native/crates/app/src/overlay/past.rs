//! Past searches beside the price check: the list, and what the window shows while the mouse is on it.
use super::*;
use woke_dock::play::tools::past::{ID as ICON, SHOWN};
use woke_panel::past::{Past, PastEvent, PastList, read_all, read_one};

pub(super) struct PastOpen {
    pub list: Entity<PastList>,
    _heard: Subscription,
    /// The check the window goes back to while another is only looked at, and what it's heard by.
    settled: Option<(Checked, Vec<Subscription>)>,
}

impl Overlay {
    pub(super) fn toggle_past(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.shut_past(cx) { return }
        let (Some(books), Some(Open { shown: Shown::Window(Checked { view: View::Check(_), .. }), .. })) = (self.books.clone(), &self.open) else { return };
        let shelf = self.shelf();
        let list = cx.new(|cx| PastList::new(books.kit.clone(), shelf, window, cx));
        let heard = cx.subscribe_in(&list, window, |this: &mut Overlay, _, e: &PastEvent, w, cx| match e {
            PastEvent::Show(p) => this.look_at_past(p, w, cx),
            PastEvent::Leave => this.back_from_past(cx),
            PastEvent::Pick(p) => this.pick_past(p, w, cx),
            PastEvent::Close => { this.shut_past(cx); }
        });
        self.past = Some(PastOpen { list, _heard: heard, settled: None });
        self.past_shown(cx);
    }
    /// True: it was open.
    pub(super) fn shut_past(&mut self, cx: &mut Context<Self>) -> bool {
        if self.past.is_none() { return false }
        self.back_from_past(cx);
        self.past = None;
        self.past_shown(cx);
        true
    }
    /// The window's button says so, and the mouse is felt on the list too.
    fn past_shown(&mut self, cx: &mut Context<Self>) {
        let on = self.past.is_some();
        if let Some(Open { shown: Shown::Window(Checked { view: View::Check(p), .. }), .. }) = &self.open { p.clone().update(cx, |p, cx| p.past_open(on, cx)) }
        self.redrawn();
        cx.notify();
    }
    pub(super) fn past_kept(&self, cx: &mut Context<Self>) {
        if let Some(p) = &self.past { p.list.clone().update(cx, |l, cx| l.reload(cx)) }
        // The icon has the last ones.
        let (shelf, poe2) = (self.shelf(), self.game == Game::Poe2);
        let read = cx.background_spawn(async move { let all = read_all(&shelf, poe2); serde_json::to_value(all.iter().rev().take(SHOWN).collect::<Vec<_>>()).unwrap_or_default() });
        cx.spawn(async move |this, cx| {
            let last = read.await;
            let _ = this.update(cx, |this, cx| if poe2 == (this.game == Game::Poe2) { this.play.icons.update(cx, |p, cx| p.tell(ICON, "kept", &last, cx)) });
        }).detach();
    }
    /// One picked from its icon while you play or not: the window grows out of it. `all`: with the list beside it.
    pub(super) fn open_past(&mut self, ts: f64, all: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(books) = self.books.clone() else { return };
        let from = self.play.icons.read(cx).icon_at(ICON).map_or_else(|| window.mouse_position(), |b| b.center());
        let (shelf, poe2) = (self.shelf(), self.game == Game::Poe2);
        cx.spawn_in(window, async move |this, cx| {
            let read = cx.background_spawn(async move { let e = read_all(&shelf, poe2).into_iter().find(|e| e.ts == ts)?; read_one(&books.kit, &shelf, e) }).await;
            let _ = this.update_in(cx, |this, w, cx| {
                if poe2 != (this.game == Game::Poe2) { return }
                let Some(past) = read else { return this.note("This search can't be opened any more", cx) };
                this.past_window(&past, from, w, cx);
                if all && this.past.is_none() { this.toggle_past(w, cx) }
            });
        }).detach();
    }
    fn past_window(&mut self, past: &Past, from: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(view) = self.make_view(Ok(past.check.clone()), Ask::No, true, cx) else { return };
        if let View::Check(p) = &view { p.update(cx, |p, cx| p.put_past(past, false, cx)) }
        let at = (self.rect.x + (f32::from(from.x) * self.scale) as i32, self.rect.y + (f32::from(from.y) * self.scale) as i32);
        let checked = Checked { side: self.side_of(&view, cx), view, right: at.0 > self.rect.x + self.rect.w / 2, at };
        self.picked_in_play(cx);
        window.focus(&self.keys, cx);
        self.takes_past(past, &checked, window, cx);
        let heard = self.hear(&checked, window, cx);
        self.grows_from = Some(from);
        self.show(Shown::Window(checked), heard, Instant::now(), Duration::ZERO, window, cx);
        self.stand(cx);
        // One before it, just unpinned, no longer goes with the mouse.
        if std::mem::take(&mut self.leaves) { self.feel() }
        platform::open_overlay_now();
        cx.notify();
    }
    /// It is the check now, as if its key had been pressed.
    fn takes_past(&mut self, past: &Past, checked: &Checked, window: &mut Window, cx: &mut Context<Self>) {
        self.web.update(cx, |w, _| w.close_trade());
        let item = past.check.item.clone();
        self.text = if item.raw_text == "VIRTUAL_ITEM" { String::new() } else { item.raw_text.clone() };
        self.item = Some(item);
        (self.last, self.carded) = (Some(checked.clone()), None);
        self.judge_checked(checked, window, cx);
    }

    /// A check as it was searched then, with nothing sent.
    fn past_checked(&self, past: &Past, preview: bool, cx: &mut Context<Self>) -> Option<Checked> {
        let Some(Open { shown: Shown::Window(Checked { right, at, .. }), .. }) = &self.open else { return None };
        let (right, at) = (*right, *at);
        let view = self.make_view(Ok(past.check.clone()), Ask::No, true, cx)?;
        if let View::Check(p) = &view { p.update(cx, |p, cx| { p.put_past(past, preview, cx); p.past_open(true, cx) }) }
        // What's beside it is hidden by the list, until it is settled.
        let side = if preview { None } else { self.side_of(&view, cx) };
        Some(Checked { view, side, right, at })
    }
    /// In the window's place, which stays where it is. Gives back what was there.
    fn swap_checked(&mut self, now: Checked, heard: Vec<Subscription>, cx: &mut Context<Self>) -> Option<(Checked, Vec<Subscription>)> {
        let Some(Open { shown: Shown::Window(c), _events, .. }) = &mut self.open else { return None };
        let was = (std::mem::replace(c, now), std::mem::replace(_events, heard));
        self.stand(cx);
        Some(was)
    }
    fn look_at_past(&mut self, past: &Past, window: &mut Window, cx: &mut Context<Self>) {
        if self.past.is_none() { return }
        let Some(checked) = self.past_checked(past, true, cx) else { return };
        let heard = self.hear(&checked, window, cx);
        let was = self.swap_checked(checked, heard, cx);
        // From one to the next: what it goes back to is still the first.
        if let Some(p) = self.past.as_mut().filter(|p| p.settled.is_none()) { p.settled = was }
    }
    fn back_from_past(&mut self, cx: &mut Context<Self>) {
        let Some((checked, heard)) = self.past.as_mut().and_then(|p| p.settled.take()) else { return };
        checked.view.set_pinned(self.pinned, cx);
        self.swap_checked(checked, heard, cx);
    }
    fn pick_past(&mut self, past: &Past, window: &mut Window, cx: &mut Context<Self>) {
        if self.past.is_none() { return }
        let Some(checked) = self.past_checked(past, false, cx) else { return };
        self.takes_past(past, &checked, window, cx);
        let heard = self.hear(&checked, window, cx);
        self.swap_checked(checked, heard, cx);
        if let Some(p) = &mut self.past { p.settled = None }
    }
}
