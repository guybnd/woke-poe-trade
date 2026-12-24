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
pub(super) struct Rig { up: bool, typing: bool }

fn tell(line: String) { println!("rig {line}"); }

/// Its lines, from a thread of their own.
pub(super) fn listen() -> mpsc::UnboundedReceiver<String> {
    let (tx, rx) = mpsc::unbounded();
    std::thread::spawn(move || for line in std::io::stdin().lines() {
        let Ok(line) = line else { return };
        if tx.unbounded_send(line).is_err() { return }
    });
    rx
}

impl Overlay {
    pub(super) fn rig_up(&self) -> bool { self.rig.as_ref().is_some_and(|r| r.up) }
    pub(super) fn rig_told(&mut self, line: &str, window: &mut Window, cx: &mut Context<Self>) {
        let (word, rest) = line.trim_end().split_once(' ').unwrap_or((line.trim_end(), ""));
        match (word, rest) {
            ("areas", on) => {
                let up = on == "on";
                if let Some(r) = &mut self.rig { r.up = up }
                self.on_screen();
                platform::set_hit_areas(if up { &PLACES } else { &[] });
            }
            // This thread draws the window and answers Windows for it: now it doesn't.
            ("hang", ms) => { tell("hangs".into()); std::thread::sleep(Duration::from_millis(ms.parse().unwrap_or(3000))) }
            ("restore", on) => platform::send(Cmd::RestoreClipboard(on == "on")),
            ("stash", text) => { platform::page_asked(&Said::StashSearch(text.into())); }
            ("chat", text) => { platform::page_asked(&Said::Chat { text: text.into(), at_once: true }); }
            ("hide", _) => self.hide_all(!self.hidden, window, cx),
            _ => {}
        }
        tell(format!("did {line}: open={} active={} pinned={} hidden={} through={}", self.open.is_some(), self.active, self.pinned, self.hidden, self.through));
        cx.notify();
    }
    pub(super) fn rig_heard(&mut self, e: &Event) {
        let Some(r) = &mut self.rig else { return };
        match e {
            Event::MouseOver(ids) => tell(format!("over {ids:?}")),
            Event::Pressed { id, right } => tell(format!("told {id} {}", if *right { "right" } else { "left" })),
            Event::KeyboardLost => { r.typing = false; tell("lost".into()) }
            Event::Alt(down) => tell(format!("alt {down}")),
            Event::SeeThrough(on) => tell(format!("through {on}")),
            Event::ChatFailed { text } => tell(format!("dropped {text}")),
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
        if !self.rig_up() { return vec![] }
        let real = |v: i32| px(v as f32 / self.scale);
        PLACES.iter().map(|a| {
            let id = a.id;
            div().absolute().left(real(a.rect.x)).top(real(a.rect.y)).w(real(a.rect.w)).h(real(a.rect.h)).bg(TIP_BG).border_1().border_color(ACCENT).text_color(FG).child(["takes", "told", "box"][id as usize - 1])
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, w, cx| {
                    tell(format!("click {id}"));
                    if id == 3 && let Some(r) = &mut this.rig { r.typing = true; w.focus(&this.keys, cx); platform::ask_keyboard(3) }
                    cx.stop_propagation();
                }))
                .on_mouse_up(MouseButton::Left, move |_, _, _| tell(format!("let go {id}")))
                .into_any_element()
        }).collect()
    }
}
pub(super) fn new() -> Rig { Rig { up: false, typing: false } }
