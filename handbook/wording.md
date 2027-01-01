# Wording

For every text a player reads: names, buttons, menus, headings, empty states, hovers, notes. Guy is tired of wordy, home-made text in every new feature.

**A short noun players know from the game or the trade site. Not a sentence about what it does.**

1. **Look it up first.** The game's own word, then the trade site's, then poe.ninja's or Path of Building's. Make one up only when none of them has it, and say so when you hand over.
2. **Name the thing, not what happens.** "Item Highlight", not "Box around your item".
3. **Every name has the game's capitals** (Guy, 1 January 2027): buttons, headings, menu rows, tabs, settings, choices, tools: "Minimum Roll", "Move Up", "Pin to the Toolbar". Small words (a, the, of, in, on, to, for, and, or, per, with, at, by, from, as) stay small inside a name. Hovers, messages, explanations and states ("No runs yet") are plain sentences. The check refuses a name without them.
4. **No explanation where the control says it.** No grey line under a control, no second sentence. What needs explaining goes on the hover, as an example: "If your roll is 100: 10%: 90+".
5. **Leave out what nobody asked.** A line beginning "Each hit does" got "who cares, remove that".
6. **The same thing has one name everywhere:** on the control, in Settings, in search, in the notes.

At most: 4 words for a name, button or heading, 5 for a menu row, 8 for an empty state, 25 for a hover.

## Guy's corrections

| Was | Is |
| --- | --- |
| Box around your item | Item Highlight |
| Change its numbers | Modifies Base Stats |
| Leave it empty | Empty Socket |
| 4 mods (on the Sockets line) | socketed runes |
| Item tooltip (a style) | In Game Tooltip Style |
| Size | Size Scaling |
| tick, untick, ticked | select, deselect, selected |
| at its best | high roll |
| every mod a high roll | perfect roll |
| The wheel picks another rarity | `[[Scroll]] to change` |
| Ticked at the start | Auto Select |
| Counts as obvious from | Minimum Tier |
| Corrupted: Any, Like mine | Corruption: Any, Match |
| Rolls start at; Fill stat values | Minimum Roll |
| Search again after a click | Auto Search |
| Search rares at once | Instant Rare Search |
| What runes would add | Rune Preview |
| Show the seller | Seller Name |
| Close after Travel to Hideout | Close on Travel |
| Lines: Normal, Tight | Line Spacing: Normal, Compact |
| Extra time to prevent spurious Rate limiting | Request Delay |
| Keep the offer bubble | Offer Duration |
| Ping on a new offer | Offer Sound |
| Show an icon in the dock | Dock Icon |
| Refresh your Faustus listings by itself | Auto Refresh Faustus |
| Own colours for the app | Custom Colours |

## Before anyone sees it

From `spike/native`:

1. `node tools/words.mjs` prints every text your branch adds or changes, old and new. `!` marks what the check refuses.
2. Give that print and this page to **a fresh reviewer**, a new agent that hasn't seen the feature and isn't told why a text is there. For each line it answers: keep, a shorter one, or remove. Do what it says, or write down why not.
3. Only then hand the branch over for Guy's dev copy.

The check is `tools/test/words.test.mjs`, at every join. Lengths and refused words are in `tools/test/names.mjs`: **when Guy corrects a word, add it there and here in the same change.** A text that must stay goes in `words-kept.json` with the reason. `names-owed.json` holds what is older than the check and may only get shorter; when it says some are right now, run `node tools/words.mjs shrink`.
