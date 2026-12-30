# The price server

A small job on Guy's devbox saves poe.ninja's prices every hour, for everybody. The app's price graphs use them for the hours a player's own app was closed (from 2.0.6). It also keeps every hour for good, so leagues can be compared later.

## How it fits together

| Part | Where | Who reads it |
| --- | --- | --- |
| The job: `price-hours.sh` and the program `price_hours` | devbox, `~/work/price-hours`, cron at minute 7 of every hour | |
| The last 7 days: `poe1.json`, `poe2.json` | branch `price-hours` of this repo: one commit, replaced each time | players' apps |
| The archive: every price of every hour, from 30 December 2026 | devbox, `~/work/price-hours/archive/<game>/<league>/<ms>.json.gz` | nobody yet |
| The archive's copy | private Cloudflare R2 bucket `woke-price-archive` | the rebuild below |
| The alarm | `.github/workflows/price-hours.yml`: fails, and GitHub mails, when prices are 5 hours old or the copy a day | Guy |

The code: `spike/native/tools/price-hours.sh`, `spike/native/tools/price-archive-copy.sh`, `spike/native/crates/net/examples/price_hours.rs`. The app's side: `spike/native/crates/net/src/prices/hours.rs`.

- Only the newest league of each game. A new league is picked up by itself, and the 7 days start again.
- PoE 1's uniques, gems and other kinds with many versions are in the archive, but not in the 7 days: every player would download them.
- `before-archive.hours.gz` holds the 26 hours before the archive began, in the shape of the 7 days and without those kinds.
- The branch's address is built into released apps. Never rename or delete the branch `price-hours`.
- **Never delete the archive, here or in Cloudflare.** poe.ninja can't be asked for a past hour again.
- **One machine at a time.** Two would overwrite each other's week. Before a second one is set up, take the job's line out of the first one's `crontab -e`.

## Rebuild on a new machine

One command does it, and can be run again whenever something was missing. Nothing of the old machine is needed. Players keep the last week meanwhile, and only the hours in between are lost.

1. **What it needs:** Linux that is always on, with cron running, and:

   ```bash
   sudo apt install git gh curl python3 cron util-linux build-essential
   ```

   Rust, from <https://rustup.rs>. On the devbox it's in `~/work/rust`, and setup finds it there.
2. **GitHub** (Guy signs in): `gh auth login`, with an account that may push to this repo.
3. **The Cloudflare key** (Guy makes it, nobody can read the old one again): Cloudflare, R2 Object Storage, Manage API tokens, Create Account API token. Object Read & Write, only the bucket `woke-price-archive`, no expiry. Put the Access Key ID, the Secret Access Key and the address `https://<account>.r2.cloudflarestorage.com` in `~/homelab/secrets/r2-price-archive.txt`, a line each, then `chmod 600` it. Never in a chat, a commit or a log. Delete the old token there.
4. **Set it up:**

   ```bash
   git clone --depth 1 https://github.com/guybnd/woke-poe-trade.git
   cd woke-poe-trade
   bash spike/native/tools/price-hours.sh setup
   ```

   It builds the job, installs it, brings the 7 days back from GitHub and the archive from Cloudflare, and sets the schedule. It ends with "All set." or says what is not done.
5. **Check it** after the next minute 10: the end of `~/work/price-hours/log` says `copied … to Cloudflare` and `uploaded …`. Then `gh workflow run price-hours.yml` runs the alarm's check once, which must pass.

Without the Cloudflare key players still get their prices: do that part later and run setup again.

## When something is wrong

| What you see | What to do |
| --- | --- |
| The alarm says the job stopped | Read `~/work/price-hours/log`. Machine off, cron line gone or files lost: run setup. |
| `poe.ninja answered 403` or `429` | They refuse us. Don't try more often: tell Guy. |
| `poe.ninja answered` something else, or `no prices of <league>` | Usually over by the next hour, above all in a league's first hours. |
| `copy: … was refused` | The key is gone or was replaced: step 3, then the next hour copies what was missed. |
| `no week here, and GitHub answered …` | The job won't upload over the week players have. It tries again next hour. |
| `… is damaged` | Move that file out of `~/work/price-hours/files`: the next run brings the week back from GitHub. |

After a change to how prices are read, build it and run `price-hours.sh install`: merging alone doesn't reach the devbox.

## Decided

- Hourly, not every 30 minutes (Guy, 30 December 2026).
- The archive is kept for good, in Cloudflare rather than in a repo (Guy, 30 December 2026).
- Open: poe.ninja hasn't been asked for permission.
