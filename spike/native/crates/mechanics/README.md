# League mechanics

What each league mechanic drops and what that sells for, the one you're in now,
and Betrayal's slots with a plan for them. PoE 1 and PoE 2. Ported from
`renderer/src/web/woke/mechanics`.

- `data/`: the mechanics, their item groups, tips, places and voices. Written
  from today's tables by `goldens/mechanics` for as long as today's app has them.
- `table.rs`: reads them. `Mechanic::guide` and `Table::page` are the words of
  its settings page.
- `rows.rs`: a group's rows, best first. A thin market is told by each game's
  own rule (`woke_net::prices::trust`): today's app asks PoE 1's in PoE 2 too,
  so its "Skip low confidence" does nothing there.
- `zone.rs`: the mechanic you're in and the Expedition vendor who spoke, by the
  game's log. An area's own id counts before its name: PoE 2's castle
  "Menacing Ritual Site" is Conquerors, no Ritual.
- `betrayal.rs`: what a slot is worth, your goals, what to do with whom you meet.
- `prefs.rs`: what the player set, in the tool's own entry as today's app keeps
  it. `change` touches only the key it means. Whether the rules of thumb are
  unfolded is new there (`tipsOpen`): today the page remembers that by itself.
- `feature.rs`: follows the log all the time, and works out prices only while
  the window is open or you're in a mechanic.
- `ui/`: the window (`mod`, `prices`, `betrayal`) and the icon (`dock`).

Checks: `cargo test -p woke-mechanics`, and on Linux the window itself in both
games: `cargo run -p woke-mechanics --example mechanics_window <folder>`. The
goldens, from `renderer/`:
`node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/mechanics/mechanics.config.mts`
