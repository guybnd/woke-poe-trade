---
id: WOKEPOET-842
title: Base ranks page redesign (pick page A-D)
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T03:41:16.245Z'
    comment: Created ticket.
    id: a-2026-12-01t03-41-16-245z
  - type: activity
    user: Agent
    date: '2026-12-01T03:41:32.222Z'
    comment: 'Pick page posted: https://claude.ai/artifact/RxK1XegAHeNfXiLw3ViY1H'
    id: a-2026-12-01t03-41-32-222z
  - type: comment
    user: Agent
    comment: >-
      Built Guy's pick B with his comments, merged in PR 1325 (squash 29cfa473):
      paper doll Base ranks, rank legend filters, bulk picks/keys/brush,
      families fold, implicit gaps filled (data version 40).
    date: '2026-12-01T05:20:11.454Z'
    completionComment: true
    id: c-2026-12-01t05-20-11-454z
  - type: status_change
    from: Require Input
    to: Ready
    user: Agent
    date: '2026-12-01T05:20:11.454Z'
  - type: comment
    user: Agent
    comment: Base ranks paper doll (pick B) live on master and in the dev build.
    completionComment: true
    date: '2026-12-01T05:20:16.465Z'
    id: c-2026-12-01t05-20-16-465z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T05:20:17.425Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.183Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1325'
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
> **TL;DR** Guy finds Gear › Base ranks (8 drag columns) outdated. Four concepts on a pick page; build the pick.

Pick page: https://claude.ai/artifact/RxK1XegAHeNfXiLw3ViY1H (db choice/ranks {pick A|B|C|D, note}, choice/general).
- A Stash tab: shelf of art per rank.
- B Paper doll (recommended): slot on doll → ladder by drop level, T1 choice row per base.
- C On the floor: each base as its rare label, ground per rank.
- D Ledger: rank tiles + grouped rows + bulk picks.
Source: E:\Git\woke\scratch\base-ranks (src.html, build.py, atlas.webp).
