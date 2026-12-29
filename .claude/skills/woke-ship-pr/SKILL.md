---
name: "woke-ship-pr"
description: "Ship a woke-poe-trade change end to end: checks, review, release notes, What's new, merge, ticket and cleanup. Use whenever opening, finishing or merging a PR in this repo."
---

# Ship a woke-poe-trade PR

Guy's standing flow. Don't ask him for any step here; report when it's live, blocked or over its time. Run `guy-review` before posting the result.

## 1. Before the PR

- Work in a git worktree, never the main clone and never a separate clone (on Guy's PC: `E:\Git\woke-wt\<name>`, see handbook/guys-setup.md).
- Steps, commands and time limits: "How a feature is made here" in CLAUDE.md. Finished work joins master with `node tools/join.mjs`, without a pull request. Section 4 is for what needs one: game data that installed apps take from master, and work from the cloud.
- Item lists: any new visible item name needs the item tooltip (`WItemRow` or `v-item-tip`) or the tip-audit gate fails every fake-game test. A new list needs a fake-game spec.
- Data: a change to `renderer/public/data/*/items` or `stats.ndjson` needs `node src/assets/bump-data-version.mjs` in `renderer/`. Master data ships to players at once.
- Perf budgets (startup JS, allJs, RAM) are only trimmed, never raised without Guy. Move code to lazy chunks to fit.

## 2. Notes that ship with it

- `release-notes/<branch>.md`: one user-facing bullet in its own file, so notes never conflict.
- A player-facing feature also gets a What's new line in its own file, `renderer/src/web/woke/tab-bar/news/<branch>.ts` (fields in that folder's README): new `id`, `since` = the native release it ships in, `note` starting "New: ", a real Show me target (tab + spot, or a sample in `NEWS_DEMOS`) or no Show me. Bug fixes and polish get no What's new line.

## 3. Review

- Who needs one: handbook/ways-of-working.md, "Pull requests". Once, at the end.
- Anything odd you can't prove is fine stays flagged as open until Guy confirms.

## 4. PR and merge

- Open the PR, subscribe to its activity, and also schedule a `send_later` check-in about 12 minutes after every push until it merges (conflicted PRs stop sending wakes).
- Cloud thread: confirm a Tests run exists for the head sha; if none within a few minutes, dispatch `test.yml` on the branch.
- Merge only after the PR body has a `## Proof` section, per handbook/ways-of-working.md.
- Merge on green master checks with a standalone `gh pr merge N -R guybnd/woke-poe-trade --squash` (never chained, never `--admin`). Cloud threads use the GitHub MCP squash merge.
- Wait for CI with one background `gh pr checks N -R guybnd/woke-poe-trade --watch`, not repeated polling.
- Notes and What's new lines are one file per PR, so conflicts are rare; resolve any as a union. If a green PR keeps losing its slot, tell the coordinator so all threads with open PRs hold merges.
- Never `git stash` during a merge.

## 5. After merge

- Never call `finish_ticket` after a self-merge (it opens duplicate PRs). Instead: `update_ticket` with the PR link, then move it to Ready, then Done (cloud threads ask the coordinator).
- Remove your merged worktree the way handbook/guys-setup.md ("Folders") says: its folder links first, or the main clone's node_modules can go with it.
- Kill any dev servers, watchers or tails you started.
- Reply with one line: what is live, where Guy sees it, and the total time.