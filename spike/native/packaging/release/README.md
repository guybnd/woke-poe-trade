# Releasing the native app

Nothing here publishes by itself. Every command that could says first what it would change, and does it only with
the words `publish native <version>` typed behind it. Each release needs Guy's yes.

| File | What it does |
|---|---|
| `make.sh <version> <folder> [<version before>]` | builds and checks every file of a release from this checkout |
| `make.sh parts <folder> [<version> [<version before>]]` | the page, the starter and the packer alone: GitHub's second machine makes them while the first compiles the app. With a version it also runs every check of a release on one with a stand-in for the app, so a mistake beside the app shows in minutes |
| `verify.mjs <folder> <version> [<version before>]` | opens each file: right sums, no lock of a test build, given to 0 of 100 |
| `rollout.mjs …` | who gets it: a pre-release, everybody, shares, the brake (`withdraw`), the Discord post, status |
| `try.mjs`, `stand-in.mjs` | the whole rollout on this PC with 100 players and today's own updater; nothing leaves the PC |
| `notes.md` | the text of the GitHub release |
| `../real.json` | the real app: its names and addresses. `../last-of-today.mjs` sets the last version of today's app |
| `/.github/workflows/native-release.yml` | the same build on GitHub's machine, with every test, in groups at the same time, and the signed build record. A new module is tested in the group `rest` by itself. The PC there is set to Melbourne time, which the recorded answers are from. Starts only by hand, once per release: a push or a merge starts nothing. It can't make a release |

## The number

**2.0.0**. Fixes are 2.0.1, 2.0.2 and so on, a bigger update is 2.1.0. The leagues aren't in the number but beside it, as
a label: "PoE 1: 3.30 · PoE 2: 1.0", the leagues this version was made for. It says nothing about how new the game data
is, which the app fetches by itself. The label comes from `renderer/src/web/woke/shared/leagues.json`; a new league
changes it there, and `rollout.mjs` refuses notes that don't start with the version and that label.

Today's app has 1.x and never gets a higher first number. It gets no more releases: its code and its `release.yml` are
gone from master. `make.sh`, `native-release.yml` and `rollout.mjs` take 2.0.0 and up. Whoever goes back to today's app has it skip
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
So there are two shares, one for each app: `everybody` sets both to 100, `stop` both to 0.

## The first release: 2.0.0, to everybody at once

1. Master has the small `native-release.yml` that only refuses, and a `release.yml` and `discord-release.yml` that leave
   native's tags alone (branch `native-release-master`). GitHub starts by hand only what has a file there, and then runs
   the chosen branch's own.
2. `gh workflow run native-release.yml --ref native-release-prep -f words="publish native 2.0.0"`:
   GitHub builds and checks every file, signs the build record and keeps the files in a draft. Without the words it is
   a dry run that keeps nothing.
3. `gh release download native-ahead-2.0.0 -D <folder>`, then `verify.mjs <folder> 2.0.0`, and the sums in SHA256SUMS.txt.
4. Then, each line first without `--word`:

```sh
R="node spike/native/packaging/release/rollout.mjs"
$R testers <folder>   --word "publish native 2.0.0"   # a pre-release, and native's own feed at 0. Nobody's app sees it
$R everybody 2.0.0    --word "publish native 2.0.0"   # native's feed, then today's share, and last "latest"
$R status
$R announce 2.0.0     --word "publish native 2.0.0"   # the Discord post, once the addresses were read from outside
```

5. The website's texts: branch `native-release-day`. README and the front page lead to "latest" by themselves.

`testers` makes the tag, which GitHub keeps for good. The Discord post can only be deleted by hand, in Discord. All
else can be undone. `gh` must be signed in as a person with the `workflow` scope.

`today <version> <share>` and `native <version> <share>` give it to a part of the players instead.

## When it goes wrong: the brake

```sh
$R withdraw 2.0.0 --word "publish native 2.0.0"
```

In this order, so that it may be cut off anywhere: 1.330.47 is "latest" again, native's feed gives nothing, `latest.yml`
of 2.0.0 says 0, 2.0.0 is a pre-release, its setup is taken off, its page says it is withdrawn. Then it reads the public
addresses back, which can take 5 minutes for the feed. A step that fails doesn't hold up the others; run the same line
again until it ends with "Nobody gets it any more".

| A player who | after the brake |
|---|---|
| hasn't looked yet | keeps 1.330.47, at once: GitHub doesn't keep the answer for "latest" |
| has it downloaded and waiting | keeps 1.330.47: setup asks "latest" again before it touches anything, says it stopped, and the old app opens |
| is past setup's last question, a few seconds | gets native, and can go back |
| has native | keeps it until they go back, or a better one comes. Its own updates stop within 5 minutes and its next look |
| runs a setup they downloaded by hand | gets native: a setup run by hand asks nobody |
| clicks Download on the website or README a minute later | gets 1.330.47 |
| clicks the setup's link in the Discord post | finds nothing. Delete the post by hand |

**Use it at once** when an app doesn't open, something saved is gone, a filter in the game is changed wrongly, or two
players report the same crash. The app sends nothing home: a fault is seen only when a player says so.

`stop <version>` only sets both shares to 0. Neither takes native away from who has it. For them:

- **A better one, under a higher number,** also when it is the code from before: `make.sh 2.0.1 <folder> 2.0.0` (or the
  workflow with "before" filled in), `testers`, `everybody 2.0.1`.
- **Back by themselves**: Settings › Install & updates, the icon by the clock, or by hand (`notes.md`). A version that ends
  badly three times in its first minute goes back by itself.
- **Who went back stays back**, also from a repaired one, until they press Undo beside "Skipping 99.0.0" in the old app's
  Settings › Install & updates or run the new setup. Say so in the notes and the post of the repaired one.

## Every later release

Merging a feature starts nothing on GitHub. The long run happens once, when a release is asked for:

1. Everything that goes in is on `native-release-prep`, and the first line of `notes.md` names the new version.
   `node tools/ready.mjs`, from `spike/native`, says in half a minute whether the run would stop before it compiles anything.
   A change for a release that has a branch of its own, `native-release-<version>`, is joined and never pushed by hand:
   `node tools/join.mjs --into native-release-<version>`, from a branch that starts there. On 27 December 2026 a help line
   pushed by hand, 5 words too long, stopped the run of 2.0.3.
2. `gh workflow run native-release.yml --ref native-release-prep -f words="publish native <version>"`. GitHub builds that
   version and runs every test. It takes the branch as it is at that moment: what lands later isn't in it. To take
   that in too, end the run with `gh run cancel <run>` and start it again. Without the words it is a dry run.
   Start nothing else on GitHub until it is done: this account gets about 20 machines at once, a release takes 12 of
   them, and whatever finds none waits. On 27 December 2026 a run waited because the others' checks had them all.
3. The files wait in a draft release, `native-ahead-<version>`. Only who may write to the repository sees it, and it is
   never published itself. Until then, about a minute, they are on the run's page, which is public.
4. `gh release download native-ahead-<version> -D <folder>`, `verify.mjs <folder> <version> <version before>`.
5. **For 2.0.3, the release stops here until Guy says it's good.** It is the first one whose programs are compiled on
   Linux. Guy runs the setup of that folder on their own PC, over the 2.0.2 they have, and plays with it over the real
   game. GitHub's machine has no graphics card and no game, so nothing else shows this. Without Guy's yes: no
   `testers`, no `everybody`. If it isn't good, build it again with `-f built_on=windows`. Once 2.0.3 is out and
   well, take this step out of here.
6. The rollout, below.

A failed test stops the release: the files get no build record, and `testers` refuses files without one. A test that
is wrong itself is put right first. For one that failed by chance: `gh run rerun <run> --failed`.

**On Linux or on Windows.** The programs for players are compiled on GitHub's Linux machine, which is about 10 minutes
quicker. The way back is one more word in the same line, `-f built_on=windows`: same steps, same checks, same signing.

The players' build and the tests are compiled from nothing every time, and a release saves nothing at GitHub: its room
there (10 GB) is for the build that every feature's check starts from.

**Watch these at 2.0.3.** The workflow was rebuilt after 2.0.2, and its dry run was green on 27 December 2026
(27 minutes). A dry run can't show these, so look at each one, and take its line out here once it was seen:

- **The draft** (job `keep`): `gh release view native-ahead-2.0.3` lists every file of SHA256SUMS.txt, and says draft.
- **The build record** (job `sign`): it starts only after the build, the parts and all tests are green. Then
  `gh attestation verify <file> -R guybnd/woke-poe-trade` passes for the downloaded setup. `testers` refuses files without it.
  It is the first record for files made on Linux.
- **The update from 2.0.2**: after `everybody 2.0.3`, a PC that still has 2.0.2 gets it by itself, opens again and has its
  settings. Tried on GitHub's machine with a stand-in for the download, never yet from the real address.
- **Off the public page** (job `clear`): the run's page has no files left once the draft has them. The dry run cleared the
  page and starter there, but had no release files to take away.
- **The early stop**: when the job "The page and the starter" fails, the players' build ends within a minute or so. Only
  seen when something is wrong there. If the build goes on instead, end the run by hand: `gh run cancel <run>`.

`testers <folder>`, then `everybody <version>`: native's players first, then those who still have today's app, and it
becomes "latest". Each release needs its setup and `latest.yml` for them.

## Checks

`node try.mjs <main/node_modules> <today.sh's folder> <today's setup>` plays all of this, wrong words and wrong
orders too. `cargo test -p woke-install` has the share and the stop inside native.
