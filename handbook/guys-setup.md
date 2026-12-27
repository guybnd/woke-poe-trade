# Guy's setup

How the project runs on Guy's PC. On another machine, keep the ideas and swap the paths.

## Folders

Everything for the project lives under one folder, `E:\Git\woke`. Nothing project-related goes loose beside it.

| Path | What |
| --- | --- |
| `woke-poe-trade` | Main clone (holds the board's `.flux-store`). Never work in it directly. |
| `wt\<name>` | One git worktree per change: `git -C woke-poe-trade worktree add ..\wt\<name> -b <branch>`. Never a separate clone. |
| `woke-dev.cmd` | Dev build launcher (dev clone `woke-poe-trade-dev`, packaged build `woke-poe-trade-build`, state `.woke-dev`). |
| `scratch\<name>` | Logs, PR drafts, screenshots, mocks. |
| `tools\` | `shot.mjs` (screenshots with the repo's Playwright), `pick-check.mjs`, `ninja.mjs` (poe.ninja overview, 1 h cache). The pick page tools also ship in `.claude/skills/pick-page/`. |
| `wt-sweep.mjs` | After your PR merges, run `node wt-sweep.mjs --apply` in the background. It removes worktrees that are clean, merged, idle 48 h with no open PR. Never hand-delete worktrees: `git worktree remove` follows the node_modules junctions and once wiped the main clone's node_modules. |

## Threads

- Guy runs many Claude threads at once from a claude.ai project with a coordinator. Threads run on his PC over Remote Control in `E:\Git\woke`, at most 15 at a time; the rest queue.
- A thread can only message the session that started it; the coordinator relays to other threads.
- Every remote or long command gets a timeout. Anything over about 2 minutes runs in the background.
- Scripts longer than one line go in a file and run from there (inline `node -e` with nested quotes keeps breaking).
- On the laptop only: about three threads at most build native code at a time: the laptop has 16 GB and one build uses nearly all of it. `cargo` there waits for its turn by itself, so never call `cargo.exe` by its path. If the queue breaks builds, `node C:/GitHub/woke/tools/line/cargo/install.mjs off` switches it off; tell Guy.

## Event Horizon board

- Local ticket board, workspace WOKEPOET, reached through its MCP server. Bind first: `bind_workspace` with the main clone's path; the binding can drop mid-session, so bind again on a "not bound" refusal. Retry once on `ECONNRESET`.
- After a self-merge never call `finish_ticket` (it merges again by branch name and opens a copy PR). Instead: `update_ticket` with the PR link, `change_status` Ready with what shipped, then `change_status` Done.
- Cloud threads can't reach the board; they tell the coordinator and a PC thread updates the ticket.

## Dev build (the old overlay)

- One thread owns `woke-dev.cmd` at a time; others hand their branch to the coordinator. The owner switches with `woke-dev.cmd <branch>` (branch must be pushed and contain master).
- `woke-dev.cmd status` shows what's running. Never run `woke-dev.cmd packaged` (it once wiped the config). Never git-merge into the dev clone by hand.
- Only one copy of the app runs at a time. Dev settings save to the real config.
- Inspect the running overlay over CDP at `127.0.0.1:9333`. While Guy plays, never open extra windows over PoE (test Electron windows, browsers).

## Games

- PoE 1 and PoE 2 are Steam installs. `GAME_DATA_SOURCE=steam` makes `scripts/game-data` read them instead of GGG's patch CDN (`POE1_STEAM_DIR` / `POE2_STEAM_DIR` override the paths).
- Guy plays on one of the PCs threads work on, which is why checks go through `scripts\woke-check.cmd` (see CLAUDE.md).

## Never open home-network pages in the built-in browser

Each new site in the Claude app's browser asks for approval on the PC, which Guy usually doesn't see, so the session hangs.
