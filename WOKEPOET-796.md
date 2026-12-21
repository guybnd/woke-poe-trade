---
id: WOKEPOET-796
title: PoE 2 areas data file (F4)
status: Released
priority: None
effort: M
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-729
history:
  - type: activity
    user: Agent
    date: '2026-11-30T14:41:02.145Z'
    comment: Created ticket.
    id: a-2026-11-30t14-41-02-145z
  - type: activity
    user: Agent
    date: '2026-11-30T14:41:02.145Z'
    comment: Created as subtask of WOKEPOET-729.
    id: a-2026-11-30t14-41-02-145z
  - type: activity
    user: Agent
    date: '2026-11-30T14:47:23.250Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1228 open; adversarial
      review done and fixed; waiting on CI.
    id: a-2026-11-30t14-47-23-250z
  - type: comment
    user: Agent
    comment: 'PR 1228 reviewed, green, merged.'
    date: '2026-11-30T15:43:31.922Z'
    completionComment: true
    id: c-2026-11-30t15-43-31-922z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T15:43:31.922Z'
  - type: comment
    user: Agent
    comment: >-
      data/poe2/areas.json (424 areas by Client.txt id, game 0.5.5.10, from
      RePoE's WorldAreas export) + build script + PoE 2-only loader
      src/assets/data/poe2/areas.ts. 1.0 swap = rerun
      scripts/build-poe2-areas.mjs and check its "left out" list.
    completionComment: true
    date: '2026-11-30T15:43:33.277Z'
    id: c-2026-11-30t15-43-33-277z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T15:43:43.459Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.944Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1228'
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
Wave 1 foundation F4 of the PoE 2 plan. data/poe2/areas.json keyed by Client.txt area id (acts, interludes, towns, hideouts, waystone maps, boss arenas), built from RePoE's PoE 2 WorldAreas export by renderer/scripts/build-poe2-areas.mjs; loader src/assets/data/poe2/areas.ts loads only in PoE 2. 1.0 swap (WOKEPOET-736) = rerun the script. Branch poe2-areas.
