---
id: WOKEPOET-1045
title: 'Loot filter: price-driven chancing bases (PoE 1 + PoE 2)'
status: Released
priority: Medium
effort: M
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-17T06:43:09.640Z'
    comment: Created ticket.
    id: a-2026-12-17t06-43-09-640z
  - type: comment
    user: Agent
    comment: >-
      Three picks before building: (1) replace NeverSink's chancing section or
      add to it? (2) count a base by its best unique or by the chance-weighted
      average? (3) default threshold, for example 5 div?
    date: '2026-12-17T06:43:12.093Z'
    id: c-2026-12-17t06-43-12-093z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-17T06:43:12.093Z'
    comment: >-
      Three picks before building: (1) replace NeverSink's chancing section or
      add to it? (2) count a base by its best unique or by the chance-weighted
      average? (3) default threshold, for example 5 div?
  - type: activity
    user: Agent
    date: '2026-12-17T06:46:37.471Z'
    comment: Updated description.
    id: a-2026-12-17t06-46-37-471z
  - type: comment
    user: Agent
    comment: >-
      Guy: 1) replace NeverSink's chancing section in our own filter, 2)
      chance-weighted average, 3) default 2 div.
    date: '2026-12-17T06:46:38.372Z'
    id: c-2026-12-17t06-46-38-372z
  - type: swimlane_change
    swimlane: require-input
    action: cleared
    user: Agent
    date: '2026-12-17T06:46:38.372Z'
    comment: >-
      Guy: 1) replace NeverSink's chancing section in our own filter, 2)
      chance-weighted average, 3) default 2 div.
  - type: activity
    user: Agent
    date: '2026-12-17T06:46:54.175Z'
    comment: Updated description.
    id: a-2026-12-17t06-46-54-175z
  - type: status_change
    from: Grooming
    to: Todo
    user: Agent
    date: '2026-12-17T06:46:57.334Z'
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-17T07:19:09.767Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-17t07-19-09-767z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-17T07:19:09.767Z'
  - type: activity
    user: Agent
    date: '2026-12-17T08:14:57.915Z'
    comment: Updated implementation link.
    id: a-2026-12-17t08-14-57-915z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1664. Chancing bases now follow today's unique prices, with
      a chance-weighted average and a 2 div line by default, in PoE 1 and PoE 2.
      They replace NeverSink's fixed chancing tiers, and the card sits on Loot ›
      Uniques. Heavy and Leather Belt fall under the line: follow-up
      WOKEPOET-1049.
    date: '2026-12-17T08:15:02.810Z'
    completionComment: true
    id: c-2026-12-17t08-15-02-810z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-17T08:15:02.810Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-17T08:15:04.646Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:43:58.805Z'
swimlane: null
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1664'
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** In our own filter, replace NeverSink's fixed chancing list with a price-driven one: a normal base shows as a chancing base when the chance-weighted average of the uniques it can become is 2 div or more.

## Today
- We keep NeverSink's own **Chancing bases** section as it is (`hh` = Leather and Heavy belts, `names.ts:201`; *Recipes and links* in `nav.ts:99`; PoE 2 *Gear › Chancing bases* in `poe2/sections.ts:77`; `7chancing.mp3` sound).
- That list is fixed. A base like Utility Belt only shows if NeverSink puts it there, and nothing checks current unique prices.
- We already price a base by the uniques it can be, with chances (Uniques tab, Alt+F card, `shared/uniques-on-base`). Boss-only and non-drop uniques are already marked as not chanceable. Today that is used for **unique** drops only.

## Decided (Guy, 2026-12-17)
1. **Replace** NeverSink's `chancing` section in our own filter. Don't keep both.
2. Value = **chance-weighted average** of the chanceable uniques on the base. Not the best unique.
3. Default threshold **2 div**.

## Build
- Rule: **normal, non-corrupted** bases whose chance-weighted average over their chanceable uniques is at or above the threshold.
- Leave out uniques a Chance Orb can't make (boss-only, league rewards, vendor recipes).
- Settings: on/off and the threshold (default 2 div). Its own look, with the chancing sound.
- Filter UI: list the matching bases, each with its average and the uniques behind it, with item tooltips on each row.
- PoE 1 and PoE 2. PoE 2 chancing works differently, so check which uniques it can make there.

## Acceptance criteria
- [ ] Our own filter no longer writes NeverSink's `chancing` rules. It writes one price-driven chancing rule instead (PoE 1 and PoE 2).
- [ ] A base is listed when the chance-weighted average of its chanceable uniques is at or above the threshold (default 2 div). Normal, non-corrupted only.
- [ ] Boss-only, league-reward and vendor-recipe uniques are left out of the average.
- [ ] Settings have on/off and a threshold. Matches get their own look and the chancing sound.
- [ ] The filter UI lists matching bases with their average and uniques, each row with an item tooltip.
- [ ] Tests use real bases from each game (for example Heavy Belt / Utility Belt in PoE 1, plus a PoE 2 base). A fake-game spec runs the list with `game: 'poe2'` as well as PoE 1.
