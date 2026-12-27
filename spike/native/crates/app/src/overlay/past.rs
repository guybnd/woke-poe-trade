//! Past searches beside the price check: the list, and what the window shows while the mouse is on it.
use super::*;
use woke_panel::past::{Past, PastEvent, PastList};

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
    pub(super) fn past_kept(&self, cx: &mut Context<Self>) { if let Some(p) = &self.past { p.list.clone().update(cx, |l, cx| l.reload(cx)) } }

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
        self.web.update(cx, |w, _| w.close_trade());
        let item = past.check.item.clone();
        self.text = if item.raw_text == "VIRTUAL_ITEM" { String::new() } else { item.raw_text.clone() };
        self.item = Some(item);
        let heard = self.hear(&checked, window, cx);
        (self.last, self.carded) = (Some(checked.clone()), None);
        self.judge_checked(&checked, window, cx);
        self.swap_checked(checked, heard, cx);
        if let Some(p) = &mut self.past { p.settled = None }
    }
}
