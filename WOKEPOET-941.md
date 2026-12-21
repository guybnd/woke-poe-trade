---
id: WOKEPOET-941
title: PoE 2 stash value without a stash API
status: Released
priority: None
effort: L
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-661
history:
  - type: activity
    user: Agent
    date: '2026-12-08T05:50:27.243Z'
    comment: Created ticket.
    id: a-2026-12-08t05-50-27-243z
  - type: activity
    user: Agent
    date: '2026-12-08T05:50:27.243Z'
    comment: Created as subtask of WOKEPOET-661.
    id: a-2026-12-08t05-50-27-243z
  - type: activity
    user: Agent
    date: '2026-12-08T06:02:20.594Z'
    comment: Updated description. Changed effort to L.
    id: a-2026-12-08t06-02-20-594z
  - type: activity
    user: Agent
    date: '2026-12-08T06:02:34.661Z'
    comment: Updated description.
    id: a-2026-12-08t06-02-34-661z
  - type: status_change
    from: Grooming
    to: Todo
    user: Agent
    date: '2026-12-08T06:02:38.250Z'
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-08T06:02:40.708Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-08t06-02-40-708z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-08T06:02:40.708Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-08T06:33:02.571Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-08t06-33-02-571z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-08T06:33:02.576Z'
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-08T06:33:31.513Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-08t06-33-31-513z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-08T06:33:31.513Z'
  - type: activity
    user: Agent
    date: '2026-12-08T06:33:37.495Z'
    comment: >-
      Trade allowance meter split out to WOKEPOET-942 (design
      https://claude.ai/artifact/9pby2na2DsGGrkAKdQ6urj); this PR ships its
      store main/src/woke/trade-allowance.ts.
    id: a-2026-12-08t06-33-37-495z
  - type: activity
    user: Event Horizon
    date: '2026-12-08T07:04:32.748Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-08t07-04-32-748z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-08T07:04:32.758Z'
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-08T07:24:25.928Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-08t07-24-25-928z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-08T07:24:25.928Z'
  - type: activity
    user: Agent
    date: '2026-12-08T07:24:30.268Z'
    comment: >-
      PR open: https://github.com/guybnd/woke-poe-trade/pull/1447 (CI running).
      Local checks, main tests and the PoE 2 fake-game spec pass.
    id: a-2026-12-08t07-24-30-268z
  - type: activity
    user: Agent
    date: '2026-12-08T07:33:57.483Z'
    comment: Updated implementation link.
    id: a-2026-12-08t07-33-57-483z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1447 (merged): PoE 2 stash sync (experimental, off by
      default). Public tabs are read from the trade2 site with a third of the
      allowance, a pause during price checks and a stop on 429. Syncs run hourly
      between maps; Sync now has a 15-min cooldown. There are item-type
      exclusions, and the trade allowance store/op 'trade-allowance' has no UI
      yet. Delivered: https://claude.ai/artifact/1uMU8TztNzqRAP2uLCNyPW
    date: '2026-12-08T07:34:05.210Z'
    completionComment: true
    id: c-2026-12-08t07-34-05-210z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-08T07:34:05.210Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-08T07:34:09.206Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.000Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1447'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** GGG gives no PoE 2 stash API. Guy picked A (public tabs via trade2 search by account) on https://claude.ai/artifact/Brb5nHFPhzsnVigvvFutLh. Build as an experimental, off-by-default "PoE 2 stash sync" in Net worth.

## Spike 2026-12-08 (through the dev build's /proxy, app session + UA)
- character-window get-characters / get-stash-items with realm=poe2: realm ignored, returns PoE 1 data. /api/stash/poe2 404.
- trade2 search status any + account filter, Standard: 1588 results, 100 ids per search. Fetch: item + listing.stash {name,x,y} + price + indexed date.
- Limits: search account 3/5s, IP 8/10s 15/60s 60/300s 600/3h; fetch account 6/4s, IP 12/4s 16/12s 100/300s 1000/3h.

## Design
- Switch "PoE 2 stash sync (experimental)" beside the stash reader row, PoE 2 only, one-time warning on turning on (public tabs only, trade allowance shared, experimental).
- Main reader: category + price-band split searches (each under 100), fetch only new ids, drop unlisted ids; a third of every rate window; pause while a price check/trade search runs; stop on 429/errors; at most 100 fetches per sync.
- Sync between maps (hideout/town) at most every 30 min, plus Sync now, with progress.
- Net worth PoE 2: tabs with value (poe.ninja PoE 2 prices), items with tooltips, footer "Read N min ago from the trade site".

## Acceptance criteria
- [ ] Off by default; PoE 1 Net worth unchanged (its tests pass unchanged)
- [ ] Split search lists every listed item; incremental resync fetches only new ids
- [ ] Rate share is a third of each window, backs off on 429, pauses for price checks
- [ ] PoE 2 Net worth shows tabs + value + item tooltips; fake-game spec with real PoE 2 rows
- [ ] Unit tests with real sanitised trade2 replies

## Test plan
- testing/main: parse of real trade2 fetch replies, split logic (buckets over 100 split, totals), incremental resync, rate share + 429 + price-check pause, per-sync fetch cap.
- renderer: tab grouping/valuation with PoE 2 prices.
- e2e fake-game spec (poe2) showing the stash rows with tooltips; PoE 1 Net worth specs unchanged.
