# Ways of working

How work on Woke PoE Trade gets done. Anyone picking the project up, human or Claude, follows this. Product decisions live in [decisions.md](decisions.md); machine-specific notes for Guy's PC live in [guys-setup.md](guys-setup.md). Repo coding rules are in [../CLAUDE.md](../CLAUDE.md) and [../DEVELOPING.md](../DEVELOPING.md).

Skills that automate most of this are in [../.claude/skills](../.claude/skills): `woke-ship-pr`, `pick-page`, `poetools-pick-page`, `woke-bug-hunt`, `guy-review`. Claude Code picks them up from the repo.

## Who decides what

- Guy owns the product. Visible changes, design questions and anything that changes a feature's goal go to him as a pick page (below). Everything reversible that is clearly right (a bug fix, a failing check, a small gap) is just done and reported.
- Question every idea, Guy's included. If an idea is redundant, not needed, or a simpler option exists, say so and offer the better option with a one-line reason. Never treat "maybe X" as a spec.
- When something looks wrong and isn't settled, never assume it's fine. Flag it as open until Guy confirms it.
- Ask only for steps that can't be undone: releases, tags, destructive data changes, security, money. Guy approves each release for now.
- Never park reversible work on "say go", and never wait for Guy to leave the game. Swapping or restarting the dev overlay is always fine.

## One ticket per piece of work

- Every piece of work gets a ticket on the board before code. Multi-part work gets an epic with one ticket per pick or piece, not a private list.
- Questions for Guy go on a pick page or decision card; the ticket gets a one-line note linking to it.
- Guy's board is Event Horizon, workspace WOKEPOET (see [guys-setup.md](guys-setup.md)). On another setup, use whatever board you have, with the same rule.

## Pick pages (mockups and decisions)

Every visible change is shown as a mockup before it's built, and Guy answers inside the page. Build them with the `pick-page` / `poetools-pick-page` skills; the look file is [../.claude/pick-look.md](../.claude/pick-look.md).

- Options A/B/C (2 to 4), one marked Recommended. Each with a mock, one "Does" line and one "Costs" line.
- Every question explains itself: what's wrong in 2 or 3 plain sentences, a real example (a real item, log line or number), and what is live now, exactly. A page Guy can't decide from alone is not done.
- Two looks that never mix: mocks in the real game/app look (Fontin, game-look colours, bronze frames) inside a tagged screen box; all notes in plain Inter on a neutral grey page. Pages are dark, never bright.
- Picks save on click, one doc per question. No Send button. A "Done, send my picks" button at the bottom.
- Run the pick checker before publishing (it clicks every option and fails on anything that doesn't save).
- Show app defaults on a fresh profile, never Guy's own settings.
- Once every question has a pick, start building. No "build" message is needed. Overnight, build the recommended option while picks are pending.
- Comments on a page are change requests.
- Proposals and ideas go in a page or artifact, not a chat list.

## Pull requests

The `woke-ship-pr` skill runs this end to end.

1. **Worktree per change.** Never work in the main clone. Never a separate clone.
2. **Checks.** Typecheck, lint, unit tests. Use `scripts\woke-check.cmd` (see CLAUDE.md: it avoids stuttering the game while Guy plays). GitHub requires the master checks to be green before a merge. Test only the modules the change reaches (native app: `node tools/affected.mjs` in `spike/native`), once, when the work is done. Everything runs once per release.
3. **Adversarial review.** A separate reviewer, not the author, does a bug pass on the diff, once, at the end; fix what it finds.
   - Always: new features, bigger changes, and anything touching prices, trade searches, saved settings, sign-in or the updater, even two lines.
   - Not needed: a small fix in one module with a test that failed before and passes now.
   - Exceptions: loot filter PRs run in fast mode, and tiny visual or wording-only fixes (CSS, copy, icons, layout tweaks with no logic change) skip the separate review. Local checks and CI still run.
4. **Notes.** A user-facing note in `release-notes/<branch>.md` (one bullet). A player-facing feature also gets a What's new line in `renderer/src/web/woke/tab-bar/news/<branch>.ts` (rules in CLAUDE.md). Bug fixes and polish get no What's new line.
5. **Proof.** The PR body has a `## Proof` section before merge:
   - **Tests:** the tests added or run, by file, with pass counts, and what was checked in PoE 1 and in PoE 2.
   - **Before/after:** for a fix, run the new test against master's code, paste the failing line, then show it passing on the branch. For a visible change, before and after screenshots. For a refactor, which existing tests cover it.
   - **Not shown:** anything that couldn't be proven (needs the real game, live trade site), flagged as open.
   - "CI is green" alone isn't proof.
6. **Merge.** The thread that wrote the PR merges it itself once review and checks pass, with a standalone `gh pr merge N -R guybnd/woke-poe-trade --squash`: never chained with `&&` or `;`, never `--admin`. Pushes to master are blocked.
7. **After merge.** Move the ticket to Done, put master on the dev build, clean up worktrees with the sweep script, delete the branch on GitHub if it's still there (a native branch joined with `git merge` always is), kill any watchers or servers you started. Report to Guy only when it's live or blocked. A daily sweep (`.github/workflows/branch-sweep.yml`) deletes landed branches that were missed; it never deletes work that hasn't landed, so delete throwaway and test branches yourself.

### Batch, don't trickle

All fixes from one pick page, one Delivered page or one round of Guy's comments go into one PR, not one PR per comment. Split big builds across separate agents, on one branch.

### Merge conflicts

Release notes and What's new lines are one file per PR so PRs don't conflict. If a green PR keeps losing its merge slot to other merges, call a merge freeze: every thread with an open PR holds until it lands.

### Naming bans (commits, PR titles, branches, release notes, What's new)

- Never name the reference loot filter (the community filter we compare against). Say "reference filter" or describe the change. Existing code identifiers can stay.
- Never name closed-source sites an idea was rebuilt from. Say "the mock page".

### Perf budgets

For the old overlay, by hand only (GitHub no longer checks them): budgets in `testing/perf/budgets.json` (startup JS, all JS, filter weights, overlay heap, RAM) are only ever trimmed, never raised, unless Guy approves. Fit a feature by lazy-loading, sharing or removing code. Measure the packaged build, not dev.

### Data

A change under `renderer/public/data` (items, stats) needs `node src/assets/bump-data-version.mjs` in `renderer/`, because master data ships to players at once.

## Both games

Every change must work in PoE 1 and PoE 2 and must not break the other game, even when it touches only one game's tool.

- Test both: automated tests with a real item from each game at minimum (PoE 2 items and logs are in `testing/fixtures/poe2`). A new or changed screen gets a fake-game spec run with `game: 'poe2'` as well as PoE 1.
- Shared code that runs in PoE 2 needs a PoE 2 test or a game check that hides it there.
- Reports and PR bodies say what was checked in each game.

## Delivered pages

When a visible feature or batch ships, publish one "Delivered" page per batch: real screenshots of the finished result from the dev build (PoE 1 and PoE 2 side by side where both apply), one card per feature with its PR link, click-to-enlarge shots, a comment box, and a Done button. Look at the final shots yourself first: anything plainly wrong (cut-off text, a title that contradicts its content) gets fixed before the page goes out, never listed for Guy to mark Fix or Leave. Only a real choice of taste or product goes on the page as a question. Guy reviews delivered work against it. Reuse shots already taken for checks; skip it for non-visible changes.

## Bug hunts and audits

Use the `woke-bug-hunt` skill. Audit the app as every user gets it (fresh default profile). Sort each finding: sure bug (fix it), design question (pick page), unverified (flag as open). One batch PR for the fixes. An "independent" review doesn't build on earlier audits.

## Before you deliver anything

Run the `guy-review` skill: did you do the whole job, is it fixed at the root, did you look at the result yourself, what's redundant, is it slop?

## How to talk to Guy

- He reads on his phone, often hours later. Lead with the outcome in one sentence, with the link. Short, plain words.
- Decisions summarised at the bottom (TL;DR), or "Nothing for you to decide".
- Name things in words, never a ticket or PR number alone.
- Say what you couldn't verify and how he can check it.
- A draft of a message Guy will send himself goes as plain text in a code block, never a send card.
- No slop: no filler, no hint lines or captions under controls, no uppercase eyebrow labels, no emoji in UI, no em dashes, no repeating the same source name over and over. Never write "dearest"; say "most valuable".
