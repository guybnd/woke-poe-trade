//! `--rig`, only beside `--title` and off otherwise: what `examples/acts.rs`
//! needs to try the game's own actions and the dock's places on a real PC, with
//! no dock and no tool's page. It puts up three places at fixed spots, says in
//! the log what they hear, and does what it reads on its input, a line each.
use super::*;
use crate::platform::HitArea;

/// In real pixels: one that takes clicks, one only told of, and one with a box to type in.
const PLACES: [HitArea; 3] = [
    HitArea { id: 1, rect: Rect { x: 100, y: 200, w: 200, h: 100 }, takes: true },
    HitArea { id: 2, rect: Rect { x: 100, y: 350, w: 200, h: 100 }, takes: false },
    HitArea { id: 3, rect: Rect { x: 100, y: 500, w: 200, h: 100 }, takes: true },
];
pub(super) struct Rig { up: bool, pub(super) typing: bool, places: [HitArea; 3], /** Dragging the first one takes it along: from where, and it was where. */ drag: Option<((i32, i32), Rect)>, moves: bool, /** What a click on the first one types in the chat. */ says: Option<String>, /** The next item takes so many ms. */ slow: u64 }

fn tell(line: String) { println!("rig {line}"); }

/// Its lines, from a thread of their own.
pub(super) fn listen() -> mpsc::UnboundedReceiver<String> {
    let (tx, rx) = mpsc::unbounded();
    woke_base::spawn("rig", move || for line in std::io::stdin().lines() {
        let Ok(line) = line else { return };
        if tx.unbounded_send(line).is_err() { return }
    });
    rx
}

impl Overlay {
    /// An item whose window hangs the overlay as it is made, once.
    pub(super) fn rig_hangs(&mut self) { if let Some(ms) = self.rig.as_mut().map(|r| std::mem::take(&mut r.slow)).filter(|ms| *ms > 0) { std::thread::sleep(Duration::from_millis(ms)) } }
    pub(super) fn rig_up(&self) -> bool { self.rig.as_ref().is_some_and(|r| r.up) }
    pub(super) fn rig_told(&mut self, line: &str, window: &mut Window, cx: &mut Context<Self>) {
        let (word, rest) = line.trim_end().split_once(' ').unwrap_or((line.trim_end(), ""));
        if word == "rounds" { return self.rig_rounds(rest.split(' ').filter_map(|n| n.parse().ok()).collect(), window, cx) }
        match (word, rest) {
            ("areas", on) => {
                let up = on == "on";
                if let Some(r) = &mut self.rig { (r.up, r.places, r.moves, r.drag, r.says) = (up, PLACES, false, None, None) }
                self.on_screen();
                platform::set_hit_areas(if up { &PLACES } else { &[] });
            }
            // This thread draws the window and answers Windows for it: now it doesn't.
            ("hang", ms) => { tell("hangs".into()); std::thread::sleep(Duration::from_millis(ms.parse().unwrap_or(3000))) }
            ("slow", ms) => if let Some(r) = &mut self.rig { r.slow = ms.parse().unwrap_or(0) },
            ("restore", on) => platform::send(Cmd::RestoreClipboard(on == "on")),
            ("stash", text) => { platform::page_asked(&Said::StashSearch(text.into())); }
            ("chat", text) => { platform::page_asked(&Said::Chat { text: text.into(), at_once: true, id: None, version: None }); }
            // The one only told of takes clicks from now on, as a pin does after a while.
            ("takes", _) => if let Some(r) = &mut self.rig { r.places[1].takes = true; platform::set_hit_areas(&r.places) },
            ("says", text) => if let Some(r) = &mut self.rig { r.says = Some(text.into()) },
            ("moves", _) => if let Some(r) = &mut self.rig { r.moves = true },
            // As a click on a window of the app's does, and as if Windows then kept the front from it.
            ("open", _) => platform::open_overlay_now(),
            // Settings in the menu by the clock.
            ("menu", _) => { let _ = self.host.teller().unbounded_send(Word::OpenSettings); }
            ("shut", _) => self.shut(cx),
            // What the app hears of Windows' word on who is in front: all, half or none of it, or nothing of the game's end either.
            ("events", what) => platform::DEAF.store(match what { "half" => 1, "none" => 2, "nothing" => 3, _ => 0 }, std::sync::atomic::Ordering::Relaxed),
            // As if the keys for a screen snip were pressed: the real ones bring up Windows' tool.
            ("snip", _) => platform::send(Cmd::RigSnip),
            ("refuse", on) => {
                platform::REFUSES.store(on == "on", std::sync::atomic::Ordering::Relaxed);
                platform::REFUSES_PLAIN.store(on == "plain", std::sync::atomic::Ordering::Relaxed);
            }
            ("slow-front", ms) => platform::SLOW_FRONT.store(ms.parse().unwrap_or(0), std::sync::atomic::Ordering::Relaxed),
            ("busy-opening", ms) => platform::BUSY_OPENING.store(ms.parse().unwrap_or(0), std::sync::atomic::Ordering::Relaxed),
            ("bare", on) => platform::BARE_TOLD.store(on == "on", std::sync::atomic::Ordering::Relaxed),
            ("hotkeys-only", on) => platform::HOTKEYS_ONLY.store(on == "on", std::sync::atomic::Ordering::Relaxed),
            ("own", _) => {
                let of = |n: &std::sync::atomic::AtomicU32| n.load(std::sync::atomic::Ordering::SeqCst);
                tell(format!("the own key counted {} {} times", of(&platform::OWN_COUNT), of(&platform::OWN_OPENS)))
            },
            ("keys", on) => platform::send(Cmd::LogKeys(on == "on")),
            ("hide", _) => self.hide_all(!self.hidden, cx),
            _ => {}
        }
        tell(format!("did {line}: open={} active={} pinned={} hidden={}", self.open.is_some(), self.active, self.pinned, self.hidden));
        cx.notify();
    }
    /// "rounds 1 3 10": all that is drawn here opened and shut, and after so many rounds what the
    /// app holds, with everything shut and its spare parts given back. A tool of the browser's isn't in it.
    fn rig_rounds(&mut self, told: Vec<u32>, window: &mut Window, cx: &mut Context<Self>) {
        let items: Vec<String> = [include_str!("../warm-poe1.txt"), include_str!("../warm-poe2.txt")].into_iter().skip(usize::from(self.game == Game::Poe2)).take(1).map(|t| t.replace('\r', "")).collect();
        cx.spawn_in(window, async move |this, cx| {
            let wait = async |cx: &mut gpui::AsyncWindowContext, ms| cx.background_executor().timer(Duration::from_millis(ms)).await;
            let weigh = async |this: &gpui::WeakEntity<Self>, n: u32, cx: &mut gpui::AsyncWindowContext| {
                // The loot filter's build goes 20 s after its window, and what was drawn with it.
                wait(cx, 25_000).await;
                let _ = this.update(cx, |this, cx| this.give_back(cx));
                wait(cx, 3000).await;
                let line = cx.background_spawn(async { crate::memory::line() }).await;
                tell(format!("round {n}: {line}"));
            };
            weigh(&this, 0, cx).await;
            for n in 1..=told.iter().copied().max().unwrap_or(0) {
                let _ = this.update(cx, |_, _| platform::open_overlay_now());
                wait(cx, 400).await;
                let seen = this.update_in(cx, |this, w, cx| { this.dock.update(cx, |d, cx| d.show(woke_dock::Popup::Launcher, point(px(300.), px(100.)), w, cx)); this.active }).unwrap_or(false);
                wait(cx, 700).await;
                for text in &items {
                    let _ = this.update_in(cx, |this, w, cx| { this.dock.update(cx, |d, cx| d.close_popup(cx)); this.check(text, (900, 400), true, Instant::now(), w, cx) });
                    wait(cx, 1500).await;
                    let _ = this.update_in(cx, |this, _, cx| this.close(cx));
                    wait(cx, 300).await;
                }
                let _ = this.update_in(cx, |this, w, cx| this.open_loot_at(None, w, cx));
                wait(cx, 2500).await;
                let up = this.update_in(cx, |this, _, cx| { let up = this.loot_up.is_some(); this.shut_loot(cx); up }).unwrap_or(false);
                wait(cx, 300).await;
                let _ = this.update_in(cx, |this, _, cx| this.shut(cx));
                wait(cx, 400).await;
                tell(format!("round {n} done: overlay {seen}, loot filter {up}"));
                if told.contains(&n) { weigh(&this, n, cx).await }
            }
            tell("rounds done".into());
        }).detach();
    }
    pub(super) fn rig_heard(&mut self, e: &Event) {
        let Some(r) = &mut self.rig else { return };
        match e {
            Event::MouseOver(ids) => tell(format!("over {ids:?}")),
            Event::Pressed { id, right } => tell(format!("told {id} {}", if *right { "right" } else { "left" })),
            Event::KeyboardLost => { r.typing = false; tell("lost".into()) }
            Event::Alt(down) => tell(format!("alt {down}")),
            Event::Line { number, sent } => tell(format!("line {number} {}", match sent { Ok(()) => "sent".to_string(), Err(why) => format!("dropped: {why}") })),
            Event::Lost(l) => { tell(format!("dropped {}", l.what.text())); tell(format!("why {}", if l.busy { "busy" } else { "away" })) }
            Event::KeyElsewhere(line) => tell(format!("elsewhere {line}")),
            Event::Focus { game, overlay } => tell(format!("focus game={game} overlay={overlay}")),
            _ => {}
        }
    }
    /// True: it was typed in the rig's box.
    pub(super) fn rig_typed(&mut self, key: &str) -> bool {
        let Some(r) = self.rig.as_mut().filter(|r| r.typing) else { return false };
        tell(format!("typed {key}"));
        if key == "enter" { r.typing = false; platform::give_back_keyboard() }
        true
    }
    pub(super) fn rig_drawn(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(r) = self.rig.as_ref().filter(|r| r.up) else { return vec![] };
        let real = |v: i32| px(v as f32 / self.scale);
        let me = cx.entity().downgrade();
        let mut out: Vec<_> = r.places.iter().map(|a| {
            let id = a.id;
            let at = |p: Point<Pixels>, w: &Window| { let (x, y) = real_at(p, w); format!("{x},{y}") };
            div().id(("rig", id as usize)).cursor_pointer().absolute().left(real(a.rect.x)).top(real(a.rect.y)).w(real(a.rect.w)).h(real(a.rect.h)).bg(TIP_BG).border_1().border_color(ACCENT).text_color(FG).child(["takes", "told", "box"][id as usize - 1])
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, w, cx| {
                    tell(format!("click {id}"));
                    tell(format!("pressed {id} at {}", at(e.position, w)));
                    if id == 1 && let Some(says) = this.rig.as_ref().and_then(|r| r.says.clone()) { tell(format!("line {} asked", platform::type_line(says))) }
                    if id == 1 && let Some(r) = this.rig.as_mut().filter(|r| r.moves) { r.drag = Some((real_at(e.position, w), r.places[0].rect)) }
                    if id == 3 && let Some(r) = &mut this.rig { r.typing = true; w.focus(&this.keys, cx); platform::ask_keyboard(3) }
                    cx.stop_propagation();
                }))
                .on_mouse_up(MouseButton::Left, move |_, _, _| tell(format!("let go {id}")))
                .on_mouse_up_out(MouseButton::Left, move |_, _, _| tell(format!("let go outside {id}")))
                .on_mouse_down(MouseButton::Right, move |e, w, _| tell(format!("right {id} at {}", at(e.position, w))))
                .on_scroll(move |e, w, _| tell(format!("wheel {id} {} at {}", if e.delta.pixel_delta(px(16.)).y > px(0.) { "up" } else { "down" }, at(e.position, w))))
                .on_hover(move |on, _, _| tell(format!("hover {id} {on}")))
                .into_any_element()
        }).collect();
        // Wherever the mouse is meanwhile, as the dock's own drags do it.
        out.push(canvas(|_, _, _| (), move |_, _, w, _| {
            let up = me.clone();
            w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| if phase == DispatchPhase::Capture {
                let at = real_at(e.position, w);
                let _ = me.update(cx, |this, cx| if let Some(r) = &mut this.rig && let Some((from, was)) = r.drag {
                    if e.pressed_button != Some(MouseButton::Left) { r.drag = None; return tell("drag lost".into()) }
                    r.places[0].rect = Rect { x: was.x + at.0 - from.0, y: was.y + at.1 - from.1, ..was };
                    platform::set_hit_areas(&r.places);
                    cx.notify();
                });
            });
            w.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| if phase == DispatchPhase::Capture && e.button == MouseButton::Left {
                let _ = up.update(cx, |this, _| if let Some(r) = &mut this.rig && r.drag.take().is_some() { let p = r.places[0].rect; tell(format!("dragged to {},{}", p.x, p.y)) });
            });
        }).absolute().size_0().into_any_element());
        out
    }
}
/// In real pixels from the window's top left, as the places are.
fn real_at(p: Point<Pixels>, w: &Window) -> (i32, i32) { let k = w.scale_factor(); ((f32::from(p.x) * k).round() as i32, (f32::from(p.y) * k).round() as i32) }
pub(super) fn new() -> Rig { Rig { up: false, typing: false, places: PLACES, drag: None, moves: false, says: None, slow: 0 } }
