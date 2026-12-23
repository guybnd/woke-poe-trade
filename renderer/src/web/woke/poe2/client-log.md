# PoE 2 Client.txt lines

The catalogue behind `client-log.ts` (WOKEPOET-729, wave 1 F2). English client.

Sources:

- **Guy's log**: his PoE 2 Client.txt from Dec 2024 (0.1), 4 zones, mostly patch downloads and global chat.
- **EE2**: Exiled Exchange 2's client log test (MIT), real logs from Sep 2025 (0.3) and Apr 2026 (0.4, `4.4.0j`).
- **Forum**: lines quoted in forum posts (Dec 2024 and Jun 2026), via AshLight's research notes.
- **Strings**: GGG's own message strings (BackendErrors, from LocalIdentity/poe2-data, Jan 2025). These give the exact wording, not proof the line is logged.

Every line starts `YYYY/MM/DD HH:MM:SS <counter> <hex> [LEVEL Client <pid>] `. The hex can drop a leading zero. Area lines are `DEBUG`, the rest `INFO`. Each game start writes `***** LOG FILE OPENING *****` with no prefix.

| Event | Line body | Seen in | Status |
| --- | --- | --- | --- |
| New instance | `Generating level 4 area "G1_4" with seed 3690647437` | Guy's log, EE2 | Verified |
| Zone name | `[SCENE] Set Source [The Grelwood]` | EE2, Forum | Verified |
| Between scenes | `[SCENE] Set Source [(null)]` | EE2 | Verified |
| Character select, full-screen panels | `[SCENE] Set Source [(unknown)]` | EE2 | Verified |
| World map open | `[SCENE] Set Source [Act 1]`, then `(null)`, then the zone's name again | EE2 | Verified |
| Endgame map open | `[SCENE] Set Source [Atlas]` | Forum | Verified (closing not seen) |
| You have entered | `: You have entered Clearfell.` | Strings only | Not logged in 0.1, 0.3 or 0.4. Read anyway. |
| Level up | `: Name (Mercenary) is now level 2` | EE2 | Verified |
| Death | `: Name has been slain.` | EE2 | Verified |
| Suicide | `: Name has committed suicide.` | Strings | Unverified |
| AFK | `: AFK mode is now ON. Autoreply "..."` / `: AFK mode is now OFF.` | Forum (`ON.` without the autoreply), Strings | Partly verified |
| DND | `: DND mode is now ON. Autoreply "..."` / `OFF.` | Strings | Unverified |
| Whisper out | `@To Name: text` | Forum | Verified |
| Whisper in | `@From <GUILD> Name: text` | Strings, PoE 1 | Unverified in PoE 2 |
| Trade site whisper | `Hi, I would like to buy your <item> listed for <n> <currency> in <league> (stash tab "<tab>"; position: left <x>, top <y>)` | none | Unverified: PoE 1's template assumed. Read as a plain whisper body here; the trades port parses it. |
| Joined / left | `: Name has joined the area.` / `has left the area.` | Strings | Unverified |
| Trade result | `: Trade accepted.` / `: Trade cancelled.` | Forum, AshLight live run | Verified |
| Passive points | `: You have received 2 Passive Skill Points.` (also Weapon Set) | EE2 | Verified, not read yet |
| Permanent bonus | `: Name has received +10% to [Resistances\|Cold Resistance].` | EE2 | Verified, not read yet |
| Chat | `#` global, `$` trade, `%` party, `&` guild | Guy's log, EE2 | Verified. Never read as events. |
| NPC talk | `The Bloated Miller: Split you!` | EE2 | Verified. `speakerOf` reads it. |
| Window focus | `[WINDOW] Gained focus` / `Lost focus` | EE2 | Verified, not read |
| Game version | `[HTTP2] User agent: PoE poe2_production/tags/4.4.0j Windows x64` | Guy's log, EE2 | Verified, not read |

Things a port has to know:

- Count entries by the area line. The zone line repeats every time the world map closes. Story, map log, run timeline and zone already cope; the death log does not (`death-log.ts` calls `onMap` again, and the widget re-reads the map's mods): give it a same-area, same-name guard when it's ported.
- The screen list (`SCREENS` in `client-log.ts`) is closed: a screen name not in it (a new endgame panel, say) reads as a zone and renames the current one until the next scene line. Add names as logs show them.
- PoE 2 campaign area ids look like `G1_4`, `G1_town`, `G2_1`, not PoE 1's `1_1_4`. `actFromAreaId` and `isTown` in `campaign/log-parse.ts` don't know them yet (the area data file, F4).
- Hideout and endgame map area ids weren't in any sample. Verify with a real 1.0 log.
- Main-side readers (`main/src/woke/game-log-range.ts`, the personal stash hideout check) still read `You have entered`, which PoE 2 doesn't log. They belong to PoE 1-only tools today.

Still to verify with a live log: incoming whispers and the trade site's wording, AFK with its autoreply, DND, joined/left, suicide, hideout and map area ids, and the Atlas screen on close.
