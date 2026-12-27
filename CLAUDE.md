# How a feature is made here

Guy's rules of 27 December 2026, for every thread on every machine. The app is the native one, in `spike/native`. Features start from and join `native-release-prep`; master holds the app as last released and gets that branch once per release, by one pull request. The old overlay is no longer developed.

**10 minutes at most from design to merged, ideally 5. All checking together, compiling and pictures included: under 1 minute.**

From `spike/native`, in Git Bash, after `source env.sh`:

1. **Start:** on the devbox with `lane.sh take` ("Where to run things"). Elsewhere a worktree of your own from `origin/native-release-prep`, then copy the compiled files (`spike/native/README.md`, "Building").
2. **Look at it in the live preview**, on every machine, not in a build of the whole app: `node tools/preview.mjs filter poe2` stays open and shows each saved edit. Pictures in both games: `node tools/preview.mjs pictures <folder> <views>`. The devbox's window in a browser on Guy's PC: `node tools/preview.mjs see ~/work/native-lane-1`, with the workspace it is open in. A new tool comes with its view in the preview (`spike/native/crates/look/README.md`).
3. **Check once, when the work is done:** `node tools/check.mjs`, only the changed modules' tests, and pictures where a module has them. `node tools/check.mjs <part of a picture's name>` draws only those. `GAP: it takes about 2 minutes on the devbox, not yet under 1, and only the price check has pictures.`
4. **Merge at once:** commit, then `node tools/join.mjs`. It takes in the newest `native-release-prep`, runs the picked tests on the joined code unless they passed already, and pushes. On a conflict it changes nothing and names the files. `--try` does all but the push.
5. **Report it with the total time**, design to merged. `join.mjs` ends with it, and `node tools/times.mjs` shows it so far. Run `node tools/times.mjs designed` when the design is agreed. If it says TELL GUY, do that at once.

- **Only the changed feature's tests.** Resizing a trade search never tests the screen reading.
- **No on-screen test where another way works.** All on-screen tests together, both games, stay under 5 minutes. **On-screen tests play on GitHub, never on Guy's PC:** every release run plays them, and nothing is released when one fails. Without a release: `gh workflow run native-release.yml --ref native-release-prep` (the whole dry run, about 18 minutes).
- **One build and one long GitHub run per release.** Merging never waits for it, and a late fix goes in the next release.
- **Stop and tell Guy at once where the time goes** when waiting or checking takes longer than the work, or a small feature passes 10 minutes.

# Start here

This repo carries how Guy wants the project run. Read these before your first change:

- [handbook/ways-of-working.md](handbook/ways-of-working.md): tickets, pick pages, the PR flow (review, proof, self-merge), both games, Delivered pages, naming bans, perf budgets, how to report.
- [handbook/decisions.md](handbook/decisions.md): standing product decisions: app defaults, data policy, look rules, loot filter glossary and Strictness ladder.
- [handbook/guys-setup.md](handbook/guys-setup.md): folders, worktrees, the ticket board and the dev build on Guy's PC. Adapt the paths on another machine.
- Skills in [.claude/skills](.claude/skills): `woke-ship-pr` (ship a PR end to end), `pick-page` + `poetools-pick-page` (mockup and decision pages), `woke-bug-hunt` (bug hunts and audits), `guy-review` (self-check before delivering). Pick page look: [.claude/pick-look.md](.claude/pick-look.md).

When something looks wrong and isn't settled, flag it as open until Guy confirms. Every change works in PoE 1 and PoE 2.

# Where to run things

**New feature threads for the native app run on the devbox**, three at most. Threads already going finish where they are.

- **Start there** with `~/work/native-tools/lane.sh take <branch>`: a kept workspace, already compiled, on a new branch from `native-release-prep`.
- **When it has landed:** `lane.sh free <branch>`. No other worktrees or build folders for the native app there. Build folders (`target`) unused for 3 days are deleted at night, workspaces and their files are not.
- **Everything heavy there goes through `~/work/heavy`**: the machine is shared with other projects.
- **A thread on the laptop checks on the devbox too.** `check.mjs` goes there by itself while the game is open or the PC is busy; `--devbox` asks for it. If the devbox can't be reached: `--github`, which tests the last commit, in public.
- **Only what needs real Windows goes to GitHub:** on-screen tests, Windows-only parts, the release.
- **Other work** goes to whichever machine is free, the laptop last. `GAP: the home PC has no runner registered now.`

Everywhere:

- **Never sleep or poll.** Start a slow command in the background once and do other work; you're told when it ends.
- **For the website, item data and the old overlay** run checks with `scripts\woke-check.cmd`, not npm/npx: it tests what the branch reaches, here or, with PoE open, on GitHub ("Checks while playing" in DEVELOPING.md). One test while writing is fine: `npx vitest run <file>` from `renderer/` or `testing/`.
- Stop what you start: dev servers, watchers and `tail -F`/`grep` monitors outlive the thread and keep using CPU.

**Only on the PC Guy is playing on, and nowhere else**, so the game doesn't stutter: one native build at a time, no more than 4 test workers, and while PoE is open (any `PathOfExile*` process) no full suites, type checks, `vite build`, Playwright or packaging.

# Every line item has a hover tooltip

Guy's standing rule: any row or chip that names an item, mod, sale or listing shows a proper tooltip on hover. Items use the standard game item tooltip: render the row with `WItemRow`, or put `v-item-tip="{ name, type?, variant? }"` on it (see "Item tooltip" in `renderer/src/web/woke/ui/README.md`). A sale or listing row is its item's row: same tooltip.

- It is gated. Every fake-game test fails if a visible text that is exactly an item's name (unique, base, gem, currency, card) isn't inside an element with the item tooltip (`testing/e2e/tip-audit.ts`). A new list therefore needs a fake-game spec that shows it with real rows, or the gate never sees it.
- Code that calls `showTip`/`showTipAt` with an item by hand puts `data-item-tip` on the hovered element (`v-item-tip` does it for you).
- A name that rightly has no item tooltip takes `data-no-item-tip="<why>"` on it or a parent. The reason is required, and the exemption must be a real one (the price check's own heading, the item already in a tooltip), not a missing feature.
- Mod rows aren't detected automatically yet: give them their tooltip by hand.

# Every new feature goes in What's new

Guy's standing rule: a PR that adds a feature a player would want to know about adds a What's new line in its own file, `renderer/src/web/woke/tab-bar/news/<branch>.ts` (`export default [ ... ] satisfies NewsItem[]`, see that folder's README), never in the `NEWS` list in `news.ts`: one shared list put every open PR in conflict at its top lines each time one merged. That one line drives everything players who update see: the dock's What's new icon (each line with a "Show me" button and a dismiss button), the NEW seal on the tool in All tools, and the count on the rail's All tools button. New installs see none of it.

- `id`: new and unique, and never changed later (it's what "seen" remembers).
- `wmType`: the tool that "Show me" opens. `goto`: the tab it opens on, from that tool's entry in `tab-bar/goto-targets.ts`; a tool with tabs there must name one. A feature on a tab not listed yet: add the tab there and a handler in the tool's `useGoto` (the type check asks for it). Set `settingsPage` instead when the feature lives in Settings. When the feature is one part of a tab (a column, a chip, a box, a folded section), also give it a spot: list the spot under the tool in `GOTO_SPOTS` and the line's id in `NEWS_SPOTS` (both in `goto-targets.ts`; kept off the line so startup JS doesn't grow), put `data-goto-spot="<spot>"` on the element, and give `useGoto`'s `spots` a handler that reveals it (unfold, pick the chip). Show me then scrolls to it and flashes it; without a spot, a player already on that tab sees nothing happen. A feature with no tab to open (the price check, Ctrl+Space) gets a sample in `NEWS_DEMOS` (`tab-bar/news-demos.ts`): a price check of an item that shows it, with the spot to flash, or a Ctrl+Space query. Settings only when the feature is a setting. Guy's rule: Show me shows the feature, or isn't offered. A price check line with no sample gets no Show me (`hasShowMe` in `news-demos.ts`; `news.test.ts` fails a price check line that points at Settings).
- `name`: the tool's name. `note`: one short line, starting "New: ". `since`: the release the line ships in, `main/package.json`'s version with patch + 1 (check again if a release went out before your PR merged). Lines from `news/` show first, newest release first. The line stops showing two releases later on its own. A Price check line also needs a `topic` (Tooltips, Maps, Prices & search, Related): the dock card folds Price check by it.
- Bug fixes and polish don't get a line. Expired lines can be taken out of `NEWS` whenever convenient.
- `renderer/test/woke/news.test.ts` checks that every line is well formed, that its `goto` is a real tab, its spot is on that tab and its `settingsPage` is a real page. Each Show me click and the jump it makes are written to the app log as `[ui]` lines (Settings › Debug, and the log in Report an issue). Tests read `NEWS` instead of counting lines, so adding one breaks nothing.
- One feature, one line: a tool can have several (Net worth has several), and each shows on its own in the dock.

# Release notes: one file per pull request

A PR's user-facing note goes in its own file, `release-notes/<branch>.md` (one Markdown bullet), never in `release-next-notes.md`. A shared file put every open PR in conflict with each merge, and each conflict cost a master merge and a full CI run. `release-next-notes.md` keeps the notes from before; `node scripts/release-notes.mjs` prints them all for a release (see `release-notes/README.md`).
