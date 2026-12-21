---
id: WOKEPOET-767
title: 'Net worth: Hideout stat shows 0m while the time bar shows hideout time'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-29T15:14:10.621Z'
    comment: Created ticket.
    id: a-2026-11-29t15-14-10-621z
  - type: comment
    user: Agent
    comment: PR 1172 merged after adversarial review fixes and green Tests.
    date: '2026-11-29T15:14:24.634Z'
    completionComment: true
    id: c-2026-11-29t15-14-24-634z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T15:14:24.634Z'
  - type: comment
    user: Agent
    comment: >-
      Hideout tile shows hubMs (same as the time bar); Stash in hideout shows a
      dash without map-less reads; mode-aware tips; logic in
      net-worth/hub-row.ts with tests. Not caused by PR 1165. Merged as PR 1172.
    completionComment: true
    date: '2026-11-29T15:14:34.272Z'
    id: c-2026-11-29t15-14-34-272z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T15:14:36.167Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.480Z'
needsAction: null
reviewState: approved
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1172'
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
> **TL;DR** The Per hour box's Hideout tile showed hub-only time (always ~0 since stash reads fire on hideout entry); now shows the bar's hideout time. Fixed in PR 1172.

Related: WOKEPOET-756.
