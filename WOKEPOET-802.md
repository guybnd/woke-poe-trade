---
id: WOKEPOET-802
title: PoE 2 data refresh from EE2 + rerunnable script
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
    date: '2026-11-30T14:49:50.687Z'
    comment: Created ticket.
    id: a-2026-11-30t14-49-50-687z
  - type: comment
    user: Agent
    comment: PR 1236 merged after review and green CI.
    date: '2026-11-30T16:00:24.771Z'
    completionComment: true
    id: c-2026-11-30t16-00-24-771z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T16:00:24.771Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1236: renderer/scripts/refresh-poe2-data.mjs refreshes
      data/poe2/en from EE2 (origin/dev, a45979b 2026-11-29), splits EE2's
      keystone "filter" stat groups, stops on unknown strats, runs
      poe2-trade-sync apply last when present. 4 new fixtures (3 0.5 tablets,
      keystone unique). For 1.0 (WOKEPOET-736): rerun the script.
    completionComment: true
    date: '2026-11-30T16:00:29.475Z'
    id: c-2026-11-30t16-00-29-475z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T16:00:52.239Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.930Z'
needsAction: null
reviewState: approved
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1236'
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
Plan brief 8. renderer/scripts/refresh-poe2-data.mjs pulls EE2 (origin/dev) into data/poe2/en, rebuilds client strings, stamps README. Data at EE2 a45979b (2026-11-29). 3 real 0.5 tablet fixtures. The 1.0 swap (WOKEPOET-736) reruns the script. Branch poe2-data-refresh.
