---
id: WOKEPOET-799
title: PoE 2 poe.ninja coverage + own price record (F3)
status: Released
priority: None
effort: M
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T14:46:26.694Z'
    comment: Created ticket.
    id: a-2026-11-30t14-46-26-694z
  - type: activity
    user: Agent
    date: '2026-11-30T14:53:11.748Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1234 open, review fixes
      in, CI running.
    id: a-2026-11-30t14-53-11-748z
  - type: comment
    user: Agent
    comment: >-
      PR 1234 merged: PoE 2 ninja uniques, own daily price record (7-day lines),
      Ctrl+Space unique prices.
    date: '2026-11-30T19:09:01.480Z'
    completionComment: true
    id: c-2026-11-30t19-09-01-480z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T19:09:01.480Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1234: PoE 2 poe.ninja uniques (8 categories, by base), own daily
      price record giving 7-day lines (no more all-thin), Ctrl+Space unique
      prices. Gems: ninja PoE 2 has only uncut (by level) and lineage, already
      loaded. Open: Net worth prices a runed unique at its cheapest base;
      inferred poe.ninja slugs for new types.
    completionComment: true
    date: '2026-11-30T19:09:05.227Z'
    id: c-2026-11-30t19-09-05-227z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T19:09:07.023Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.730Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1234'
swimlane: null
diffSummary:
  - file: release-next-notes.md
    additions: 1
    deletions: 0
  - file: renderer/src/web/woke/loot-filter/CurrencyCard.vue
    additions: 3
    deletions: 2
  - file: renderer/src/web/woke/loot-filter/currency-weights.ts
    additions: 83
    deletions: 17
  - file: renderer/src/web/woke/loot-filter/unique-classes.ts
    additions: 8
    deletions: 2
  - file: renderer/test/woke/filter-loot-special-rolls.test.ts
    additions: 45
    deletions: 6
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Wave 1, brief F3 of the PoE 2 all-tools plan (https://claude.ai/artifact/F7PAZyf1Evnyp76VQdeamB).

- poe.ninja PoE 2 uniques + other item categories (stash/current/item/overview, plural types: UniqueWeapons, UniqueArmours, UniqueAccessories, UniqueFlasks, UniqueJewels, UniqueCharms, UniqueTablets, UniqueSanctumRelics, PrecursorTablets).
- Gems: poe.ninja PoE 2 only prices uncut gems by level and lineage supports, both already in the exchange categories. No cut skill gem prices exist.
- Own daily price record (localStorage per league) -> 7-day lines, so graphGaps/pricedOnlyToday stop marking every PoE 2 price thin.

Branch poe2-ninja-more, worktree wt\poe2-ninja-more.
