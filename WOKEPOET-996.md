---
id: WOKEPOET-996
title: 'Prices tab redesign 2: trust, row layout, units (pick page)'
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - loot-filter
  - poe2
  - ui
  - mocks
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-15T02:18:04.561Z'
    comment: Created ticket.
    id: a-2026-12-15t02-18-04-561z
  - type: comment
    user: Agent
    comment: >-
      Pick page for the Prices tab fixes:
      https://claude.ai/artifact/KUeNEEvEYF9HkrPitsnSgt. Eight sections: trust,
      row layout, labels, units, change column, grouping, top bar, week line and
      art. Build starts once every section is picked.
    date: '2026-12-15T02:18:07.064Z'
    selfAttested: true
    id: c-2026-12-15t02-18-07-064z
  - type: status_change
    from: Require Input
    to: Todo
    user: Agent
    date: '2026-12-15T02:21:41.826Z'
  - type: comment
    user: Agent
    comment: >-
      Guy's picks (15 Dec): trust=A, row=B (two lines per row), label=A, unit=A,
      change=A, group=A, head=A, trend=A. No notes. Split into WOKEPOET-997
      (trust, first), 998 (rows/labels/change/week+art), 999 (units/sort/top
      bar).
    date: '2026-12-15T02:21:43.330Z'
    selfAttested: true
    pin: true
    id: c-2026-12-15t02-21-43-330z
  - type: comment
    user: Agent
    comment: >-
      All five parts are merged: 997 trust (PR 1563), 998 rows (1566), 999 units
      and bar (1567), 1002 round 2 (1572), 1003 fixes (1574). Open for Guy:
      whether the 7-day line may slope against the move.
    date: '2026-12-15T06:30:44.702Z'
    completionComment: true
    id: c-2026-12-15t06-30-44-702z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-15T06:30:44.702Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-15T06:30:46.287Z'
  - type: comment
    user: Agent
    comment: >-
      Follow-up merged in PR https://github.com/guybnd/woke-poe-trade/pull/1575.
      The Loot tab hover says 3 days for doubtful holds. A week line that runs
      against the move draws amber, with a hover explaining it; Guy left the
      choice to Claude ("whatever makes sense to an uninformed player"). CI
      green in both games.
    date: '2026-12-15T06:42:48.447Z'
    selfAttested: true
    id: c-2026-12-15t06-42-48-447z
  - type: comment
    user: Agent
    comment: >-
      Follow-up merged in PR https://github.com/guybnd/woke-poe-trade/pull/1576
      (Guy, 15 Dec). Each fold header has a tick box that ticks every row in
      that fold. A move to Hidden starts unticked, like a doubtful one. CI green
      in both games.
    date: '2026-12-15T06:57:23.832Z'
    selfAttested: true
    id: c-2026-12-15t06-57-23-832z
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:23.336Z'
subtasks:
  - WOKEPOET-997
  - WOKEPOET-998
  - WOKEPOET-999
  - WOKEPOET-1002
  - WOKEPOET-1003
needsAction: null
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
> **TL;DR:** The Prices tab still reads rough on real PoE 2 prices. Mocks for 8 fixes are on a pick page; build once Guy picks. Trust (section 1) first.

Guy (15 Dec), from a screenshot of PoE 2 Review all with 389 moves: prices look wrong, they draw in a cascade, and everything is in ex.

Pick page: https://claude.ai/artifact/KUeNEEvEYF9HkrPitsnSgt (source `E:\Git\woke\scratch\prices-tab-mocks\mockup.html`, built with `inline.mjs`).

## Causes found (PriceReviewTab.vue / price-review.ts on master)
1. **Trust:** a unique base row reads its top unique (`ninjaRowOf` → `it.top`). In launch week poe.ninja has 1-2 listings, so a guess of 1.2 ex becomes 1,586 ex. `ninjaDoubt` only flags gaps / low volume, not "guess replaced by a first price", so these rows are ticked and sit in Catch up.
2. **Cascade:** `.row` is flex; `.price` is `flex: 0 0 auto` after `.item`, and `.looks` takes the width of two full name labels, so the price lands somewhere else on every row.
3. **Units:** `lootPriceText` uses `lootUnit()` (ex / chaos) and never divine.
4. Labels repeat the name twice; % chip meaningless past ×3; Catch up card hides under the sticky bar; spark only where ninja has an exact row; art 16px faded.

## Sections on the page
trust, row, label, unit, change, group, head, trend (+ general). Recommended: all A.

Both games: unit section shows PoE 1 and PoE 2; every built part needs PoE 1 + PoE 2 fake-game specs.
