# What the app asks of Windows around the game

Nothing here has run on Windows yet: the rules are tested on Linux, and the
calls to Windows only compile for it. Both games.

Start with Windows is in `crates/install` (`win::place::start_with_windows`).

## Restart as admin (`admin`)

For a game that runs as administrator. `tests/admin.rs` plays 1,500 made-up
players against today's `run-as-admin.ts`: the same questions, notes, saves,
starts and ends. Two things differ on purpose: the rights come from Windows
itself, not from `whoami`, and the elevated copy starts without PowerShell.

`Admin` needs a `Desk`; all of it waits for the player, so call it from a thread
of its own. In `crates/app`:

```rust
struct Player { setup: Arc<Setup>, tell: UnboundedSender<Word> }
impl admin::Desk for Player {
    fn rights(&self) -> Rights { admin::rights() }
    fn can_restart(&self) -> bool { true }
    fn always(&self) -> bool { self.setup.prefs().always_admin }
    fn set_always(&self, on: bool) { self.setup.change_prefs(&json!({ "alwaysAdmin": on })); }
    fn ask(&self, always: bool) -> Answer { admin::ask(always) }
    fn tell(&self, words: &str) { crate::tray::say(admin::TITLE, words) }
    fn start(&self) -> Started {
        let Ok(exe) = std::env::current_exe() else { return Started::Failed };
        let mut args = crate::faults::plain(std::env::args().skip(1));
        args.extend(["--after".into(), std::process::id().to_string()]);
        admin::start(&exe, &args)
    }
    fn quit(&self) { let _ = self.tell.unbounded_send(Word::Quit); }
}
```

1. `platform.rs`, `set_game`: `if !woke_desktop::admin::can_reach(w.0 as isize)`
   emit a new event; the overlay runs `no_access()` on a thread, and the icon
   says "PoE runs as admin: restart this app as admin".
2. `tray.rs`: while the game is out of reach and `offered()`, "Restart as admin"
   (`picked()`). While that, or `always_admin` is on, "Always start as admin".
3. `main.rs`, before `faults::watch`, and not with `--watched`:
   `if admin.at_start(args.iter().any(|a| a == "--after" || a == "--after-crash")) { return }`.
   There is no `Setup` yet: read the switch with `woke_setup::prefs::Prefs::new(&paths::kept()).get().always_admin`.
   `quit` has nothing to do there.

The new copy waits 5 s for this one (`again::wait_for_last`); today's waits 20.
Quitting may take 2.5 s for the pages' last changes, so 5 is enough but tight.

## The overlay stays for screenshots (`snip`)

Win + Shift + S and Print Screen. `tests/snip.rs` plays 1,500 made-up runs of
presses, programs in front and hides against today's `snip-hold.ts`: hidden at
the same moments. In `platform.rs`, with one `Hold` in its `State` and one clock
(`GetTickCount64`):

1. `on_input`, a key going down with the game or the overlay in front:
   `if snip::is_key(k.VKey, snip::held()) { hold.arm(now); hold.front(now, &snip::in_front()) }`.
   Only the first press of a held key counts. `listen()` has to hear the keyboard
   while the overlay is open too, not only with the game in front.
2. `on_foreground`, first: `if hold.watches() { hold.front(now, &snip::in_front()) }`.
   With the game or the overlay in front again: `hold.back()`.
3. `place()`, where it calls `ShowWindow(ov, SW_HIDE)` because neither has the
   keyboard: `if hold.stays(now) { return }`. The page's window (`tools.rs`,
   `show(false)`) and closing a quick check wait for the same answer.
4. A timer at `hold.next()`: `if hold.tick(now) { place() }`.

Between the keys and the tool, today's app looks every 120 ms; here Windows says
when another program comes to the front, so nothing polls.
