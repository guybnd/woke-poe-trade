---
id: WOKEPOET-807
title: 'PoE 2 wiki data: uniques, gems, currency text, bosses by area (poe2wiki)'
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
    date: '2026-11-30T14:57:44.205Z'
    comment: Created ticket.
    id: a-2026-11-30t14-57-44-205z
  - type: comment
    user: Agent
    comment: 'PR 1239 reviewed (3 bugs fixed), CI green, merged.'
    date: '2026-11-30T15:52:32.451Z'
    completionComment: true
    id: c-2026-11-30t15-52-32-451z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T15:52:32.451Z'
  - type: comment
    user: Agent
    comment: >-
      Merged: build-poe2-wiki-data.mjs (cached, 1 req/s) writes
      data/poe2/uniques.json (480, mods/flavour/drops/variants), item-text.json
      (952 gems, 672 stackables, the Ctrl+Space pack) and bosses.json (166
      bosses, 216 area ids). Loaders in assets/data/poe2/wiki.ts, PoE 2 only.
    completionComment: true
    date: '2026-11-30T15:52:37.362Z'
    id: c-2026-11-30t15-52-37-362z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T15:52:45.902Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.930Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1239'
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
Cached, rate-limited script `renderer/scripts/build-poe2-wiki-data.mjs` (`npm run poe2-wiki-data`) reads poe2wiki.net's Cargo API + boss pages into `data/poe2/uniques.json`, `item-text.json` (Ctrl+Space pack: gems, currency/omens/runes/soul cores) and `bosses.json` (boss → area ids, area id → bosses). Loaders in `src/assets/data/poe2/wiki.ts`, PoE 2 only. Branch poe2-wiki.
