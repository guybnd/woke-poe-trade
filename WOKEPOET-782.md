---
id: WOKEPOET-782
title: Ruler step panel redesign (Alt+F / Loot)
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-649
history:
  - type: activity
    user: Agent
    date: '2026-11-30T09:55:18.576Z'
    comment: Created ticket.
    id: a-2026-11-30t09-55-18-576z
  - type: activity
    user: Agent
    date: '2026-11-30T09:55:18.576Z'
    comment: Created as subtask of WOKEPOET-649.
    id: a-2026-11-30t09-55-18-576z
  - type: comment
    user: Agent
    comment: Building Guy's pick A (popover) on branch step-popover.
    date: '2026-11-30T10:21:51.337Z'
    id: c-2026-11-30t10-21-51-337z
  - type: status_change
    from: Grooming
    to: In Progress
    user: Agent
    date: '2026-11-30T10:21:51.337Z'
  - type: activity
    user: Agent
    date: '2026-11-30T10:22:21.314Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1206 opened; review fixes
      in; CI rerunning after a lint fix.
    id: a-2026-11-30t10-22-21-314z
  - type: comment
    user: Agent
    comment: Pick A popover merged in PR 1206.
    date: '2026-11-30T10:47:08.734Z'
    completionComment: true
    id: c-2026-11-30t10-47-08-734z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T10:47:08.734Z'
  - type: comment
    user: Agent
    comment: >-
      Ruler step popover (pick A) on the All loot, page, section and gold
      rulers. Merged as f7c18aa. Open: in the real overlay, Esc is taken by the
      main process (it hides the overlay), so ✕ or a click outside closes the
      popover there.
    completionComment: true
    date: '2026-11-30T10:47:14.832Z'
    id: c-2026-11-30t10-47-14-832z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T10:47:22.782Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.227Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1206'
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
> **TL;DR** Redesign of the ruler step panel shared by the Alt+F card and the Loot tab. Picks pending on the pick page.

Pick page: https://claude.ai/artifact/8rT1ypkGs8qqLnBWgM7PAK
