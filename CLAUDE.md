# How a feature is made here

Guy's rules of 27 December 2026, for every thread on every machine. The app is the native one, in `spike/native`. Everything starts from and joins `master`, and releases are built from it. There is no other lasting branch: `native-release-prep` is gone since 28 December 2026. What players have is the newest tag `v<version>`. Two things go live from master without a release: the website, and game data (`renderer/public/data/data-version.json` and what it lists), which must work in the version players have. `join.mjs` refuses such data: it goes by pull request. The old overlay is no longer developed.

**10 minutes at most from design to merged, ideally 5. All checking together, compiling and pictures included: under 1 minute.**

From `spike/native`, in Git Bash, after `source env.sh`:

1. **Start:** on the devbox with `lane.sh take` ("Where to run things"). Elsewhere first `bash scripts/fresh-clone.sh` in the main clone, and read this file again if it says so; then a worktree of your own from `origin/master`. Nothing to copy or build first.
2. **Look at it in the live preview**, on every machine, not in a build of the whole app: `node tools/preview.mjs filter poe2` stays open and shows each saved edit. Pictures in both games: `node tools/preview.mjs pictures <folder> <views>`. The devbox's window in a browser on Guy's PC: `node tools/preview.mjs see ~/work/native-lane-1`, with the workspace it is open in. A new tool comes with its view in the preview (`spike/native/crates/look/README.md`).
   **Before Guy sees it, a wording pass:** `node tools/words.mjs` prints every text your branch adds or changes. A fresh reviewer, a new agent that hasn't seen the feature, reads that print against [handbook/wording.md](handbook/wording.md), and you fix what it finds. No branch goes to the dev copy without it, and small text changes need it too.
   **For Guy to try in the real game, load it into their dev copy**, never an installer: `node tools/dev.mjs "What is new"`, run on the laptop, with `--from ~/work/native-lane-1` for a workspace on the devbox. It waits on their dock until they press restart. Merging doesn't wait for them to try it.
3. **Check once, when the work is done:** `node tools/check.mjs`, only the changed modules' tests, and pictures where a module has them. `node tools/check.mjs <part of a picture's name>` draws only those. A small change checks in under 1 minute. `GAP: only the price check has pictures.`
4. **Merge at once:** commit, then `node tools/join.mjs`. It takes in the newest `master`, runs the picked tests on the joined code unless they passed already, and pushes. On a conflict it changes nothing and names the files. `--try` does all but the push. Into a release that's being made: `node tools/join.mjs --into native-release-<version>`, never a push by hand.
5. **Report it with the total time**, design to merged. `join.mjs` ends with it, and `node tools/times.mjs` shows it so far. Run `node tools/times.mjs designed` when the design is agreed. If it says TELL GUY, do that at once.

- **Only the changed feature's tests.** Resizing a trade search never tests the screen reading.
- **No redundant tests.** One test for each thing a player would notice breaking, or that could lose their data.
- **No on-screen test where another way works.** All on-screen tests together, both games, stay under 5 minutes. **On-screen tests play on GitHub, never on Guy's PC:** every release run plays them, and nothing is released when one fails. Without a release: `gh workflow run native-release.yml --ref master` (the whole dry run, about 18 minutes).
- **One build and one long GitHub run per release.** Merging never waits for it, and a late fix goes in the next release.
- **Stop and tell Guy at once where the time goes** when waiting or checking takes longer than the work, or a small feature passes 10 minutes.

# Start here

This repo carries how Guy wants the project run. Read these before your first change:

- [handbook/ways-of-working.md](handbook/ways-of-working.md): tickets, pick pages, the PR flow (review, proof, self-merge), both games, Delivered pages, naming bans, perf budgets, how to report.
- [handbook/decisions.md](handbook/decisions.md): standing product decisions: app defaults, data policy, look rules, loot filter glossary and Strictness ladder.
- [handbook/wording.md](handbook/wording.md): how every text a player reads is worded, with Guy's before and after pairs.
- [handbook/guys-setup.md](handbook/guys-setup.md): folders, worktrees, the ticket board and the dev build on Guy's PC. Adapt the paths on another machine.
- [handbook/price-server.md](handbook/price-server.md): the hourly price job on the devbox, its archive, and how to rebuild it all on a new machine. Only when you work on that.
- Skills in [.claude/skills](.claude/skills): `woke-ship-pr` (ship a PR end to end), `pick-page` + `poetools-pick-page` (mockup and decision pages), `woke-bug-hunt` (bug hunts and audits), `guy-review` (self-check before delivering). Pick page look: [.claude/pick-look.md](.claude/pick-look.md).

When something looks wrong and isn't settled, flag it as open until Guy confirms. Every change works in PoE 1 and PoE 2.

# Where to run things

**New feature threads for the native app run on the devbox**, three at most. Threads already going finish where they are.

- **Start there** with `~/work/native-tools/lane.sh take <branch>`: a kept workspace, already compiled, on a new branch from `master`.
- **When it has landed:** `lane.sh free <branch>`. No other worktrees or build folders for the native app there. Build folders (`target`) unused for 3 days are deleted at night, workspaces and their files are not.
- **One test while writing there:** `cargo test --profile quick -p <module> -- <names>`. Without `quick` everything compiles again.
- **Everything heavy there goes through `~/work/heavy`**: the machine is shared with other projects.
- **A thread on the laptop checks on the devbox too.** `check.mjs` goes there by itself while the game is open or the PC is busy; `--devbox` asks for it. If the devbox can't be reached: `--github`, which tests the last commit, in public.
- **Only what needs real Windows goes to GitHub:** on-screen tests, Windows-only parts, the release. `join.mjs` tests a change that needs Windows on the devbox and GitHub at the same time, by itself.
- **Other work** goes to whichever machine is free, the laptop last. `GAP: the home PC has no runner registered now.`

Everywhere:

- **Never sleep or poll.** Start a slow command in the background once and do other work; you're told when it ends.
- **For the website, item data and the old overlay** run checks with `scripts\woke-check.cmd`, not npm/npx: it tests what the branch reaches, here or, with PoE open, on GitHub ("Checks while playing" in DEVELOPING.md). One test while writing is fine: `npx vitest run <file>` from `renderer/` or `testing/`.
- Stop what you start: dev servers, watchers and `tail -F`/`grep` monitors outlive the thread and keep using CPU.

**Only on the PC Guy is playing on, and nowhere else**, so the game doesn't stutter: one native build at a time, no more than 4 test workers, and while PoE is open (any `PathOfExile*` process) no full suites, type checks, `vite build`, Playwright or packaging.

# Guy's standing rules for every feature

- **Every line item has a hover tooltip.** A row or chip that names an item, mod, sale or listing shows a proper tooltip on hover; an item's is the game's own, a sale's is its item's. In the native app: `item::names(..)`, or `item::whole(..)` for one with its own mods (`spike/native/SHARED.md`, "Items by name"). No test catches a missing one there.
- **Short names the game uses.** Read [handbook/wording.md](handbook/wording.md) before you write a label, button, heading, menu row or empty state: one page, with Guy's corrections. The check at every join refuses long names, grey lines under controls and the words Guy refused.
- **Every new feature goes in What's new**, in its own file `renderer/src/web/woke/tab-bar/news/<branch>.ts`; that folder's README has the fields. The native app is built from those files too, and a release stops when `spike/native/crates/dock/data` is older than they are. Bug fixes and polish get no line. Show me shows the feature, or isn't offered.
- **Every change a player notices gets a release note**, in its own file `release-notes/<branch>.md`, one bullet. Never in `release-next-notes.md`.
