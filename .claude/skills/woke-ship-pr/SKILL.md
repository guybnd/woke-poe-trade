---
name: "woke-ship-pr"
description: "Ship a woke-poe-trade change end to end: checks, review, release notes, What's new, merge, ticket, dev build and cleanup. Use whenever opening, finishing or merging a PR in this repo."
---

# Ship a woke-poe-trade PR

Guy's standing flow. Don't ask him for any step here; report only when it's live or blocked. Run `guy-review` before posting the result.

## 1. Before the PR

- Work in a git worktree, never the main clone and never a separate clone (on Guy's PC: `E:\Git\woke\wt\<name>`, see handbook/guys-setup.md).
- Checks: `scripts\woke-check.cmd`, never npm/npx directly. With PoE open it pushes and waits for CI; with PoE closed it runs locally at low priority. One targeted `npx vitest run <file>` is fine while iterating.
- Native app (`spike/native`): `node tools/affected.mjs --run`, once, when the work is done. It tests the modules the change reaches; everything runs once per release.
- Item lists: any new visible item name needs the item tooltip (`WItemRow` or `v-item-tip`) or the tip-audit gate fails every fake-game test. A new list needs a fake-game spec.
- Data: a change to `renderer/public/data/*/items` or `stats.ndjson` needs `node src/assets/bump-data-version.mjs` in `renderer/`. Master data ships to players at once.
- Perf budgets (startup JS, allJs, RAM) are only trimmed, never raised without Guy. Move code to lazy chunks to fit.

## 2. Notes that ship with it

- `release-notes/<branch>.md`: one user-facing bullet in its own file, so notes never conflict.
- A player-facing feature also gets a What's new line in its own file, `renderer/src/web/woke/tab-bar/news/<branch>.ts` (rules in CLAUDE.md): new `id`, `since` = package version patch + 1, `note` starting "New: ", a real Show me target (tab + spot, or a sample in `NEWS_DEMOS`) or no Show me. Bug fixes and polish get no What's new line.

## 3. Review

- A separate reviewer (not the author) does an adversarial bug pass on the diff, once, at the end; fix what it finds.
- Always for new features, bigger changes, and anything touching prices, trade searches, saved settings, sign-in or the updater, even two lines.
- Not needed for a small fix in one module with a test that failed before and passes now.
- Exception: loot filter PRs are in fast mode and skip the adversarial review.
- Anything odd you can't prove is fine stays flagged as open until Guy confirms.

## 4. PR and merge

- Open the PR, subscribe to its activity, and also schedule a `send_later` check-in about 12 minutes after every push until it merges (conflicted PRs stop sending wakes).
- Cloud thread: confirm a Tests run exists for the head sha; if none within a few minutes, dispatch `test.yml` on the branch.
- Merge only after the PR body has a `## Proof` section, per handbook/ways-of-working.md: the tests by file, a before/after against master, and anything unproven flagged as open. For a fix, run the new test against master's code and paste the failing line, then show it passing on the branch. Green CI alone isn't proof.
- Every change must work in PoE 1 and PoE 2 and not break the other game: test both (at least automated tests with real items from each), and say what was checked in each.
- Merge on green master checks with a standalone `gh pr merge N -R guybnd/woke-poe-trade --squash` (never chained, never `--admin`). Cloud threads use the GitHub MCP squash merge.
- Wait for CI with one background `gh pr checks N -R guybnd/woke-poe-trade --watch`, not repeated polling.
- Notes and What's new lines are one file per PR, so conflicts are rare; resolve any as a union. If a green PR keeps losing its slot, tell the coordinator so all threads with open PRs hold merges.
- Never `git stash` during a merge.

## 5. After merge

- Never call `finish_ticket` after a self-merge (it opens duplicate PRs). Instead: `update_ticket` with the PR link, then move it to Ready, then Done (cloud threads ask the coordinator).
- Dev build: if you own `woke-dev.cmd`, pull master in right away; otherwise hand the branch to the coordinator. Never wait for Guy to leave the game.
- Clean up merged worktrees (on Guy's PC: `node E:\Git\woke\wt-sweep.mjs --apply` in the background). Never hand-delete worktrees.
- Kill any dev servers, watchers or tails you started.
- Reply with one line: what is live and where Guy sees it.