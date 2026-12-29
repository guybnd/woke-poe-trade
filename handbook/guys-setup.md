# Guy's setup

How the project runs on Guy's PC. On another machine, keep the ideas and swap the paths.

## Folders

On `E:\Git`. The old `E:\Git\woke` folder went with a failed drive on 29 December 2026: don't recreate it.

| Path | What |
| --- | --- |
| `woke-poe-trade` | Main clone (holds the board's `.flux-store`). Never work in it directly. |
| `woke-wt\<name>` | One git worktree per change: `git -C E:\Git\woke-poe-trade worktree add E:\Git\woke-wt\<name> -b <branch> origin/master`. Never a separate clone. |
| your session's scratchpad | Logs, PR drafts, screenshots, mocks. Never loose in `E:\Git`. |
| `woke-poe-trade\.claude\skills\pick-page` | The pick page tools: `scripts\pick-check.mjs`, `scripts\shot.mjs`, `assets\template.html`. |

Removing a worktree, after its work is merged and `git status` in it is clean: first remove every folder link in it (`cmd /c rmdir <path to node_modules>` removes the link only), then `git -C E:\Git\woke-poe-trade worktree remove <path>`, never with `--force`. `git worktree remove` follows the node_modules links and once wiped the main clone's node_modules.

## Setting up a PC

What a PC needs for `check.mjs` and `join.mjs`, all of it lost once with a drive:

- **Rust:** `rustup` and a Windows SDK. `source env.sh` finds both and takes the version releases are built with. The laptop has its own toolchain, which it finds first.
- **The devbox:** `cache/devbox.json` in the folder that holds the main clone (`E:\Git\cache`), with `host`, `key` and `work`. The checks go there while the game is open. It names the machine, so it is never committed.
- **`gh`:** `gh repo set-default guybnd/woke-poe-trade` in the main clone. Without it `gh` reads, and opens, pull requests at SnosMe's project.
- **A current main clone:** threads read its `CLAUDE.md`, so `bash scripts/fresh-clone.sh` comes first.

## Threads

- Guy runs many Claude threads at once from a claude.ai project with a coordinator. Threads run on his PC over Remote Control in `E:\Git\woke-poe-trade`, at most 15 at a time; the rest queue.
- A thread can only message the session that started it; the coordinator relays to other threads.
- Every remote or long command gets a timeout. Anything over about 2 minutes runs in the background.
- Scripts longer than one line go in a file and run from there (inline `node -e` with nested quotes keeps breaking).
- On the laptop only: about three threads at most build native code at a time: the laptop has 16 GB and one build uses nearly all of it. `cargo` there waits for its turn by itself, so never call `cargo.exe` by its path. If the queue breaks builds, `node C:/GitHub/woke/tools/line/cargo/install.mjs off` switches it off; tell Guy.

## Event Horizon board

- Local ticket board, workspace WOKEPOET, reached through its MCP server. Bind first: `bind_workspace` with the main clone's path; the binding can drop mid-session, so bind again on a "not bound" refusal. Retry once on `ECONNRESET`.
- After a self-merge never call `finish_ticket` (it merges again by branch name and opens a copy PR). Instead: `update_ticket` with the PR link, `change_status` Ready with what shipped, then `change_status` Done.
- Cloud threads can't reach the board; they tell the coordinator and a PC thread updates the ticket.

## Games

- PoE 1 and PoE 2 are Steam installs. `GAME_DATA_SOURCE=steam` makes `scripts/game-data` read them instead of GGG's patch CDN (`POE1_STEAM_DIR` / `POE2_STEAM_DIR` override the paths).
- Guy plays on one of the PCs threads work on, which is why checks go through `scripts\woke-check.cmd` (see CLAUDE.md).
- While Guy plays, never open extra windows over PoE (test windows, browsers).

## Never open home-network pages in the built-in browser

Each new site in the Claude app's browser asks for approval on the PC, which Guy usually doesn't see, so the session hangs.
