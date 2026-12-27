How the native app is made: `CLAUDE.md`, "How a feature is made here". This file is about the old overlay, the website and the item data.

# How this works

There are 2 main parts of the app:

1. renderer: this is the HTML/Javascript-based UI rendered within the Electron container. This runs Vue.js, a React-like Javascript framework for rendering front-end.
2. main: includes the main app (written in Electron). Handles keyboard shortcuts, brings up the UI and overlays.

Note that these 2 both depend on each other, and one cannot run without the other.

# How to develop

The most up-to-date instructions can always be derived from CI:

[.github/workflows/test.yml](.github/workflows/test.yml) (tests) and [.github/workflows/release.yml](.github/workflows/release.yml)

Here's what that looks like as of 2026-08-01.

```shell
cd renderer
npm ci
npm run dev

# In a second shell
cd main
npm ci
npm run dev
```

# Dev preview (woke)

For quick iteration on Windows: a dedicated clone runs the app in dev mode, with
hot reload for the renderer and an automatic Electron restart for `main/`.

Setup, once: clone the repo to `<folder>\woke-poe-trade-dev` and copy
`scripts\woke-dev.cmd` and `scripts\woke-dev.ps1` to `<folder>`, outside the
clone, so switching branches never touches the running script.

```shell
woke-dev              # restart on the current branch
woke-dev <branch>     # switch to the branch (fetched from origin) and restart
woke-dev status       # show what is running
woke-dev stop         # stop the dev copy
woke-dev packaged     # stop the dev copy and start the packaged build
```

- It stops the packaged build first: all builds share one data folder and
  single-instance lock, so a second copy quits silently.
- It refuses to switch branches while the clone has uncommitted changes, and
  leaves the running app alone when it does.
- It reinstalls dependencies only when a lockfile or patch changed.
- Vite and Electron run detached, so they outlive the shell that started them.
  Logs go to `<folder>\.woke-dev`.
- The tray icon's tooltip reads `Woke PoE Trade DEV (<branch>)` in the dev copy.
- Settings save to the real config, shared with the packaged build, and each
  start keeps a copy in `<folder>\.woke-dev\config-backups`. Branches from before
  this change don't save. A plain `npm run dev` never saves. Theme, scale and
  other browser-stored preferences are separate for dev and packaged.
- No DevTools window opens unless `WOKE_DEVTOOLS=1` is set (it sat over the
  game). The debug port below still works without it.
- The overlay can be inspected on the debug port `127.0.0.1:9333`.
- Follow master: every start also starts a detached follower. While the dev copy
  runs on `master`, it fetches `origin/master` each minute and, when master
  moves, waits 90 s (so a run of merges costs one restart) and runs
  `woke-dev master`. It idles on any other branch, while the dev copy is
  stopped, or when local master has commits of its own. A failed reload waits
  30 minutes unless master moves again, and if it left the dev copy down the
  follower keeps retrying every 30 minutes rather than leaving it off. A reload
  is killed after 20 minutes. `stop` and `packaged` end it, and `status` shows
  it. It writes to `<folder>\.woke-dev\auto-reload.log`. After you copy in a new
  `woke-dev.ps1`, the running follower restarts on it a minute later.
- Runs never overlap: each start, switch, `stop` or `packaged` holds
  `<folder>\.woke-dev\run.lock`, and a second one waits for the first.

# Testing (woke)

Every pull request runs `.github/workflows/test.yml`: unit tests
(`cd renderer && npm test`), type checks, and the fake-game tests, where the
real app runs against a fake Path of Exile (hotkeys, clipboard, Client.txt,
screenshots and OCR). See [testing/README.md](testing/README.md) for how to
run them and add scenarios.

## Checks while playing

`scripts\woke-check.cmd` runs a branch's checks without loading the PC while
Path of Exile is open. Run it from anywhere inside a clone or worktree.

- With the game closed it runs lint, both type checks and the unit tests here,
  at below-normal priority. Add `-E2e` for the overlay build and the fake-game
  tests.
- With the game open (any `PathOfExile*` process) it pushes the branch and
  waits for the Tests workflow on GitHub instead, printing each job as it
  finishes and the failed logs at the end. A branch without an open PR gets the
  workflow started by hand, testing what the branch reaches as a PR would
  (`-Full` for everything). A PR opened after that run passed, on the same
  commit and with master's tip in the branch, skips its own run.
- `woke-check local` or `woke-check cloud` forces one, as does
  `WOKE_CHECKS=local|cloud`. The cloud run needs the work committed.
- Like a pull request, a local run tests only what the branch reaches: the
  unit tests importing changed files (`vitest related`) and the fake-game specs
  `testing/e2e/scope.json` lists for the changed folders, plus a smoke set.
  Shared code (the UI kit, main, the overlay core, CI) runs everything, as
  does `-Full`. Master runs everything after a merge, at most every
  2 hours, and later for the day's last merges (`gh workflow run test.yml
  --ref master` for one now). A failure there opens an issue, "Master's full test run failed", which closes
  when a later run passes.
- PoE 2-only files the spec map doesn't list (a `poe2` folder anywhere in the
  path, or a `poe2-*`, `build-poe2-*` or `refresh-poe2-*` file) run the specs
  with `poe2` in their name instead of everything. A change to
  `testing/e2e/scope.json` runs the specs whose lines it changed.

A new fake-game spec needs a line in `testing/e2e/scope.json` naming the
folders it covers (a test fails until it has one). Without folders, it runs
only when everything does.

## Runners on the PC

`scripts\pc-runner.cmd` keeps GitHub Actions runners on this PC (two by
default, in `E:\Git\woke\pc-runner`, labels `self-hosted` and `woke-pc`). The
Tests workflow sends a run's unit job and its fake-game e2e tests (one part,
6 workers, `WOKE_PC_WORKERS` to change) there when:

- the run is the owner's, from this repo. A fork's PR runs its own copy of
  the workflow, so the repo must require approval for every outside
  contributor's run (Settings > Actions > General); never approve a fork run
  that changes a workflow,
- the runners' heartbeat (repo variable `WOKE_PC_SEEN`, set every 2 minutes
  while they're up) is under 150 s old,
- and they are free: their queued and running jobs leave room for this run's
  two (`WOKE_PC_SLOTS` runners).

Anything else runs on GitHub's runners as before. The runners and their jobs
run at below-normal priority, and keep their installs, overlay build and
Chromium between runs. `pc-runner stop` clears the heartbeat, so new runs go
to GitHub, and waits up to 15 minutes for jobs already sent to the PC
(`-Now` doesn't wait). `pc-runner start` brings the runners back (`-AtLogon`
also starts them at logon, `-PauseWhilePlaying on` sends nothing new while
Path of Exile is open), `pc-runner status` shows them. A PC that shuts down
or sleeps with jobs queued for it leaves them waiting: cancel the run and
start it again (`woke-check -Rerun`), and the next run picks GitHub's runners.

## Runners on the devbox

`scripts/devbox-runner/devbox-runner.sh` keeps GitHub Actions runners on the
devbox (Linux): two that take test jobs (label `woke-devbox`, up to 10 GB each)
and a small one (`woke-devbox-small`) for the jobs that only decide or add
up. Together they never get more than 16 GB. They start with the machine.

The devbox is shared with other projects' CI and with local work, so a test job
first waits for room in the machine's slot pool (`job-started.sh`). The pool
lives on the machine, not in this repo (`/opt/slotpool`; `slots` there shows who
runs and who waits): it sizes jobs by memory, lets any project use the whole
machine while the others are idle, and decides who goes first when jobs wait.
Its settings say how long a job may wait, shorter than the job's
`timeout-minutes`, because GitHub counts that wait against it. If the pool is
missing or broken, a job starts at once (with no pool at all, it waits up to 10
minutes while the machine has less than 4 GB free).

The repo variable `WOKE_DEVBOX` says who gets the owner's runs of the Tests
workflow. `devbox-runner.sh use <mode>` sets it, and `gh variable set
WOKE_DEVBOX` does the same from any machine:

| `WOKE_DEVBOX` | |
| --- | --- |
| `off` | GitHub's machines |
| `spill` | the devbox takes the unit, website and small jobs, GitHub's machines the fake-game ones, and everything while another run's tests are on the devbox |
| `always` | the devbox only; runs wait for each other |

**If the devbox goes down, set it to `off`**: until then new runs wait for it.
Cancel the runs already waiting, then use "Re-run all jobs", not "Re-run failed
jobs", which sends them back to the devbox.

The native app's short check (`native-check.yml`, on the native branches only) runs
here too unless the mode is `off`. If no runner here has started it within 90
seconds, because they are busy or the devbox is down, GitHub's Windows machine does
it. With the devbox down the run then stays open, though its check is done: cancel
it, or set the mode to `off`. Its compiled files stay in the runner's own volume,
in `/runner/native`, and start over past 20 GB. A container without Rust and a C
compiler gets them there by itself, without root (`native-tools.sh`).

Each runner is a container with nothing of the machine's in it: no sudo, no
docker, none of its folders but the slot pool's (its program, settings and what the
machine writes for it read-only, and its state: who waits and who runs). It can reach the internet but not the home network
or the machine itself (`net.sh`; `devbox-runner.sh net-test` checks it). This repo is public, so outsiders are kept out three
times over:

- GitHub holds every outside contributor's run until the owner approves it
  (Settings > Actions > General). Never approve one that changes a workflow.
- `test.yml` sends only the owner's own runs here. A fork can edit that.
- The guard on the machine (`job-started.sh`) refuses any job that isn't the
  owner's, from this repo, before its first step. `devbox-runner.sh build` checks
  it (`guard-test.sh`), and `status` lists what it refused. A bot's pull request
  is refused too: start the Tests workflow by hand on its branch.

A Playwright update that needs new system packages, or a change to these files,
needs `devbox-runner.sh update`.

## Checks the old overlay no longer gets

The native app replaced the overlay, so since 27 December 2026 GitHub no longer
builds the overlay's Windows installer, holds it to the budgets in
`testing/perf` or starts the real Electron app on pull requests and master. All
three still run by hand: `npm run package` in `main/`, `npm run test:perf` and
`npm run test:electron` in `testing/`. Do that before another 1.x release:
`release.yml` still builds one, but nothing has tried its installer since. To
bring the jobs back, revert the commit that wrote this and put "Windows package"
back among master's required checks.

## Runner on the laptop

**It has no job any more:** it was for "Windows package", which built the old
overlay's installer on pull requests and stopped on 27 December 2026 (see "Checks
the old overlay no longer gets"). `uninstall` removes it from the laptop.

`scripts/windows-runner/windows-runner.ps1` keeps one GitHub Actions runner on
a Windows machine (label `woke-windows`) for "Windows package". The owner's runs
use it only while its heartbeat (repo variable `WOKE_WINDOWS_SEEN`) is under
150 s old, and everything else runs on GitHub's Windows machines. The heartbeat
beats only while the runner is online and idle, the laptop is on mains power,
Path of Exile isn't open and 3 GB of memory are free. If the laptop goes to
sleep with a job already sent to it, the job waits: cancel the run and start it
again.

- `install` tests the guard, downloads GitHub's runner and sets it up as a
  service (one admin prompt). `heartbeat -AtLogon` starts taking jobs, now and
  at every logon; `pause` stops, `status` shows it, `uninstall` removes it all.
- Jobs run as a Windows user of their own, `woke-runner`: not an admin, no access
  to the `-Private` folder (`C:\GitHub`), no windows on the desktop, priority
  below normal.
- The guard (`job-started.js`) gives the same answers as the devbox's and kills
  the runner's worker on a refusal. `guard-test.mjs` checks it.
- Jobs can't change the runner's own files, so it never updates itself. GitHub
  stops giving jobs to one about a month behind: run `update`. Unlike the devbox
  there is no container here: what a job writes in its own user's folders stays.

## Stand-in game test (Windows)

`npm run test:windows` in `testing/` runs the real app over a plain window with
the game's title, for both games, with an empty data folder and no internet. It
checks that the overlay finds the game, follows a move, a resize and a minimise,
gives and takes focus, and that hotkeys fire and are let go. Build `main` and
`renderer` first. It presses real keys for about a minute a game, so ask
whoever is at the PC. `-- --hidden` runs only the start, out of sight, without
keys. Run it for any change to `main/native`, `main/src/windowing` or
`main/src/shortcuts`.

# How to build

```shell
cd renderer
npm ci
npm run build

cd ../main
npm ci
npm run build
# We want to sign with a distribution certificate to ensure other users can
# install without errors
CSC_NAME="Certificate name in Keychain" npm run package
```

# The website editor

Guy edits the landing page's texts and features on a private artifact page, built from `docs/scripts/editor`. The page holds the site's content as it was when the page was published, and stores only what Guy changed, so an older page never brings an old text back.

- **After any website change is merged**, publish the page again from the newest master: `node docs/scripts/editor/build.mjs <folder>`, then publish that folder over the same artifact. Saved edits stay.
- **When Guy sends edits** (a `sent` document in the page's store, `state: "sent"`): save its `edits` to a file, run `node docs/scripts/editor/apply.mjs <file>` on a branch from the newest master, read the printed list, and open a website PR. A `CLASH` line means the site changed that text after Guy did: ask Guy.
- **Once it is live**, set that document's `state` to `live`, delete the `edits` documents that went out, and publish the page again.

# Releasing Woke PoE Trade (woke)

The app ships as "Woke PoE Trade": its own app id, data folder
(`%APPDATA%\woke-poe-trade`) and update feed (this repo's GitHub releases), so
it never mixes with a normal Awakened PoE Trade install. On first run it copies
data from `%APPDATA%\awakened-poe-trade` when that folder belongs to an earlier
build of this app (or just the settings when it's plain APT).

1. Gather the notes: `node scripts/release-notes.mjs` prints every note since
   the last release (`release-next-notes.md`, then each PR's file in
   `release-notes/`). `--fold` moves the files into `release-next-notes.md`.
2. Bump `version` in `main/package.json` (see **Version numbers** below).
3. Push a tag `v<version>` (for example `v1.330.0`).
4. `.github/workflows/release.yml` builds the Windows installer and uploads it
   to a **draft** release. Players and the auto-updater only see it once the
   draft is published on GitHub.

### Discord announcements

Every published release posts to the Discord announcements channel: version,
its notes (the release body without the install how-to and SmartScreen line,
cut to fit with a link to the rest) and links to the installer and
the release page. `.github/workflows/discord-release.yml` does it, run
by `release.yml` right after it publishes, or by GitHub when a draft is
published by hand.

Set up once:

1. In Discord, channel settings › Integrations › Webhooks › New Webhook on the
   announcements channel, then Copy Webhook URL.
2. On GitHub, Settings › Secrets and variables › Actions › New repository
   secret: `DISCORD_WEBHOOK_URL`, the copied URL.
3. Optional ping above each post: a repository *variable*
   `DISCORD_RELEASE_PING` holding `@everyone` or a role mention like
   `<@&123456789>`. No variable, no ping.

Without the secret the workflow only prints the post. To see a post or send
one again: Actions › Discord announcement › Run workflow with a tag (tick
"dry run" to only print it). Locally, `node scripts/discord-release.mjs v1.330.18 --dry-run`. A draft
made before this workflow existed won't post when published by hand (GitHub
runs the workflow from the release's own commit): run it by hand from master.

### Version numbers

From 3.30 on, versions are `major.LEAGUE.patch`, with the game's league patch
written as a number: 3.30 is `330`, so its releases are `1.330.0`, `1.330.1`
and so on, and a 4.0 league starts at `1.400.0`. The first release of a new
league sets the middle number and resets the patch to 0; every release after
it within the league raises the patch. The major number only changes for a
break in the app itself. The releases before this scheme are 0.1.0 to 0.4.3;
1.330.0 sorts after them, so installs update as usual.

The release workflow refuses a version that doesn't follow this, and the
game patch for saved search stamps (`renderer/src/web/woke/shared/leagues.json`)
moves with the middle number. The native app has its own numbers, from 2.0.0
on, with the leagues beside them as a label from that same file
(`spike/native/packaging/release/README.md`).

`npm run package` in `main/` unpacks the OCR files (`main/ocr-files`, Brotli,
hashes in `manifest.json`) into `main/build/cv-ocr` first
(`build/unpack-ocr.mjs`), so essence scan and Sessions work out
of the box. An installed app that lost them downloads the same packed files
from its own release tag, so never move or rename `main/ocr-files`. To change
one, see `main/ocr-files/README.md`. Files marked `retired` there (OpenCV) are for app versions up to 1.330.47 only and don't ship.

Useful flags: `--setup` opens the first-run setup window again, `--no-updates`
turns off update downloads. Crash reports are saved in
`%APPDATA%\woke-poe-trade\crash-reports`.

# A new league (woke)

What follows a new league by itself: the league list (read at launch; a league
that opened since the last launch is offered in the price check), poe.ninja
prices including a new league's own currency category, trade searches, the
NeverSink filter, the atlas tree and lab layouts. Items the item data doesn't
have yet are searched on trade by name until it does.

Item and stat data, both games: the "English item data" workflow reads the game's
own files and the trade site's lists every three hours and opens a pull request
when they changed. Read its changed and dropped lines, then merge it as usual;
players' apps download it within 30 minutes during a league's first two weeks.
Any PC can do the same with `node scripts/refresh-english-data.mjs --pr`, from an
up to date master. It reads
only the live patch's files: if the patch changed the game's tables, that game
fails and the run says which (`scripts/game-data/README.md`, "Patch day"). It also
stops when a trade list lost a tenth of a group, which is nearly always a partial
reply; `node scripts/poe2-trade-sync.mjs snapshot --trust` accepts it. Push your
own commit to its branch and it leaves the pull request to you. New wordings the item parser
has to know are found by the weekly "Game wording" workflow.

By hand, once the league is out (one Event Horizon ticket each):

- [ ] Item tooltips: in `renderer/`, after the patch is out, `npm run gem-tips` and `npm run base-tips` (gems, currency, cards, tattoos and bases, read from the game's own files), then `npm run tip-data -- <League>` once poe.ninja lists the league's uniques.
- [ ] Passive tree: `npm run tree-data -- "<PoB folder>/TreeData/<version>/tree.lua"` in `renderer/`, once Path of Building has the tree.
- [ ] Spare copies, used only when a download fails: `npm run spare-tree` in `renderer/` after the passive tree and once GGG's atlas export has the league (a test fails until the passive tree's art is in).
- [ ] Templar Vault rewards: `npm run vault-data` in `renderer/` re-reads the four poewiki vault pages. It names any reward line it has no poe.ninja pricing for (add it to `PRICES` in `scripts/build-vault-data.mjs`). Also recheck the vault rate after Nightmare maps (`DEFAULT_NIGHTMARE_VAULT_CHANCE` in `woke/vaults/vaults.ts`, measured from Client.txt) and whether vaults still exist at all.
- [ ] After any of these: `node src/assets/bump-data-version.mjs` in `renderer/`. They reach players without a release.
- [ ] Gem vendors (`renderer/src/web/woke/pob-builds/gem-sources.json`) when the league adds gems.
- [ ] Flip weights (`woke/scarab-flip/family-weights.ts`) when threads, orbs or oils change.
- [ ] Mechanics cheat sheets and the Betrayal board (`woke/mechanics/`), boss areas (`woke/shared/boss-areas.ts`) and essences (`woke/essence-scan/essences.ts`) when the league changes them.
- [ ] The last league's poe.ninja history file into the investment tool, once poe.ninja posts it.
- [ ] Code that only a release ships (the four items above, client_strings.js): tag a patch release.
- [ ] The league's first release: `<major>.<league>.0` (see **Version numbers**), and the league's patch in `renderer/src/web/woke/shared/leagues.json`.
