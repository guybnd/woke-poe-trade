---
id: WOKEPOET-836
title: 'PoE 2: League mechanics with PoE 2''s own mechanics'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T01:59:05.151Z'
    comment: Created ticket.
    id: a-2026-12-01t01-59-05-151z
  - type: comment
    user: Agent
    comment: 'PR 1307 merged (review fixes, CI green).'
    date: '2026-12-01T02:23:49.355Z'
    completionComment: true
    id: c-2026-12-01t02-23-49-355z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T02:23:49.355Z'
  - type: comment
    user: Agent
    comment: >-
      PoE 2 League mechanics merged: Breach, Delirium, Ritual, Expedition,
      Abyss, Trials priced from PoE 2 poe.ninja, zone/NPC detection from PoE 2
      Client.txt, Settings guide, Ctrl+Space card.
    completionComment: true
    date: '2026-12-01T02:23:50.832Z'
    id: c-2026-12-01t02-23-50-832z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T02:23:51.776Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.370Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1307'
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
Feature map row mapping-league-mechanics (Guy picked Build 2026-12-01). PR https://github.com/guybnd/woke-poe-trade/pull/1307.
