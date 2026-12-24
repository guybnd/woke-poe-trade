# What the player chose, for the price check

Reads the league and the Price check page of Settings from the settings as
saved, in both games. `tests/today.rs` compares it with what today's own code
reads: 800 settings, and 60 played-through league lists (`goldens/choices`).

Connected in `crates/app`: `overlay.rs` (`apply_choices`, and each check it
makes), `overlay/leagues.rs` (`follow_league`: the league in the settings is the
one of the whole app, and a list read again on a page is read again here), and
`panel/src/edits.rs` for "Next price checks, tick this mod", which are kept in
the settings, not in a file of their own.

`use_en` stays as `Options::new` has it.
