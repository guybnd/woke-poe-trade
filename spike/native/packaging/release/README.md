# Releasing the native app

Nothing here publishes by itself. Every command that could says first what it would change, and does it only with
the words `publish native <version>` typed behind it. Each release needs Guy's yes.

| File | What it does |
|---|---|
| `make.sh <version> <folder> [<version before>]` | builds and checks every file of a release from this checkout |
| `verify.mjs <folder> <version> [<version before>]` | opens each file: right sums, no lock of a test build, given to 0 of 100 |
| `rollout.mjs …` | who gets it: testers, shares, stop, withdraw, the Discord post, status |
| `try.mjs`, `stand-in.mjs` | the whole rollout on this PC with 100 players and today's own updater; nothing leaves the PC |
| `notes.md` | the text of the GitHub release |
| `../real.json` | the real app: its names and addresses. `../last-of-today.mjs` sets the last version of today's app |
| `/.github/workflows/native-release.yml` | the same build on GitHub's machine, with the signed build record. By hand only; it can't make a release |

## The number

**2.0.0**. Fixes are 2.0.1, 2.0.2 and so on, a bigger update is 2.1.0. The leagues aren't in the number but beside it, as
a label: "PoE 1: 3.30 · PoE 2: 1.0", the leagues this version was made for. It says nothing about how new the game data
is, which the app fetches by itself. The label comes from `renderer/src/web/woke/shared/leagues.json`; a new league
changes it there, and `rollout.mjs` refuses notes that don't start with the version and that label.

Today's app has 1.x and never gets a higher first number: `release.yml` refuses anything else and starts for `v1.` tags
only. `make.sh`, `native-release.yml` and `rollout.mjs` take 2.0.0 and up. Whoever goes back to today's app has it skip
everything up to 99.0.0 (`skip` in `../real.json`), so no version of this one comes in by itself.

## Native's own updates

`https://raw.githubusercontent.com/guybnd/woke-poe-trade/native-feed/native.json`: one file on a branch of its own,
`native-feed`, which holds nothing else. It is the newest release's `native.json` with `share` beside it: how many of
100 players get it. 0 is stop. It doesn't move with GitHub's "latest release", and its history shows every change.

- Who can change it: whoever may push to the repository. `rollout.mjs` never forces, so two changes at once can't
  overwrite each other. A change is seen within 5 minutes of GitHub's cache, then at each app's next check:
  its start, or 6 hours after the last one. An answer holds 10 minutes: before a version goes in, by an app
  that restarts for it or at the next start, it is asked for again.
- It doesn't answer, or is lost for a while: the app works as before, stays on its version, says so only in
  Settings, and asks again. An update already downloaded waits, for 3 days
  after the first time it couldn't ask; then it goes in. By then a rollout is over and a stop would have come, and
  a PC that can never reach the feed isn't left behind for ever.
- It is lost for good (the repository or the account): the address is in every installed copy, so those stay on their
  version until the player runs a new setup by hand. The releases themselves are in the same place, so a second
  address elsewhere wouldn't help. While it still answers, an update can bring a new address.
- What a stop can't do: reach who has the version already, who got a yes in the last 10 minutes, or a PC that hasn't
  been able to ask for 3 days. A start with a version waiting takes up to 4 seconds longer while it asks.

Today's players get native from `latest.yml` on the release GitHub calls "latest", with `stagingPercentage`.
So there are two shares, one for each app, and `stop` sets both to 0.

## The first release

1. The laptop's check has passed on real Windows (`../folder.sh`, `test-installer.exe --first`).
2. Master has the small `native-release.yml` that only refuses (branch `native-release-master`). GitHub starts by hand
   only what has a file there, and then runs the chosen branch's own. Nothing else has to be on master.
   For a tag, GitHub runs the workflows of the tag's own commit: those of this branch leave native's tags alone, and
   `rollout.mjs` looks before it makes the tag.
3. A dry run: `gh workflow run native-release.yml --ref native-release-prep -f version=2.0.0`. Nothing is kept.
4. The same with `-f words="publish native 2.0.0"`: it signs the build record and keeps the files with the run.
5. `gh run download <run> -n native-release -D <folder>`, then `$R testers <folder> --word "publish native 2.0.0"`:
   a **pre-release** with the setup, and the feed. No app looks at it. It refuses files GitHub has no record of building.
   `gh` must be signed in as a person with the `workflow` scope: a workflow's own token may not make a release of a
   commit whose workflows differ from master's.

Then by hand, each line first without `--word`:

```sh
R="node spike/native/packaging/release/rollout.mjs"
$R status
$R today 2.0.0 20  --word "publish native 2.0.0"   # native becomes "latest" here
$R today 2.0.0 50  --word "publish native 2.0.0"
$R today 2.0.0 100 --word "publish native 2.0.0"
$R announce 2.0.0  --word "publish native 2.0.0"   # refuses below 100
```

Any other share works the same way (`today 2.0.0 5`). From 20 on, the front page's and README's Download leads to
native too: a setup run by hand never asks for a share. The website's Download page names today's version until
master has the release day's texts (branch `native-release-day`).

| Step | Players | Go on when |
|---|---|---|
| Testers | 2 to 4, by the link | Each moved over from 1.330.47 on a real PC and played an evening. Both games were played. One went back and came again. Sign-in, Net worth, the loot filter and price checks work. No crash report |
| 20 | about 6 of 30 | A day has passed. The setup was downloaded about that often (`status` on GitHub's release page). Nobody was left without a working app, nobody lost anything they had saved, and no fault without an answer |
| 50 | about 15 | Another day, the same, and somebody of the new ones plays the other game |
| 100 | everybody | The post goes out when it has been at 100 for some hours |

That is 3 to 4 days from testers to everybody. Players who wait keep 1.330.47 with its faults, so don't rest on a step
that is fine. The app sends nothing home: a fault is seen only when a player says so, or in the download counts.

**Stop at once** when an app doesn't open, something saved is gone, a filter in the game is changed wrongly, or two
players report the same crash.

## When it goes wrong

```sh
$R stop 2.0.0     --word "publish native 2.0.0"    # nobody new gets it, from either app
$R withdraw 2.0.0 --word "publish native 2.0.0"    # also: 1.330.47 is "latest" again, and Download leads to it
```

Neither takes native away from who has it. For them:

- **A better one, under a higher number.** Also when the better one is the code from before: an app never goes to a lower
  number by itself. `make.sh 2.0.1 <folder> 2.0.0` (or the workflow with "before" filled in), then
  `testers`, `native 2.0.1 20` and `100`, and only then `today 2.0.1 <share>`. The order is held by the script.
- **Back by hand**: Settings › Install & updates, or the icon by the clock.
- A version that ends badly three times in its first minute goes back by itself.

## Every later release

`native <version> <share>` first, for players who have native; then `today <version> <share>` for those who still
have today's app, which also makes it "latest". Each release needs its setup and `latest.yml` for them.

## Checks

`node try.mjs <main/node_modules> <today.sh's folder> <today's setup>` plays all of this, wrong words and wrong
orders too. `cargo test -p woke-install` has the share and the stop inside native.
