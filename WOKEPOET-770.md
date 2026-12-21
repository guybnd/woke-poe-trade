---
id: WOKEPOET-770
title: 'Loot filter Always on page: icons, less text, and which rules start Always'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
  - ux
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-30T03:04:06.453Z'
    comment: Created ticket.
    id: a-2026-11-30t03-04-06-453z
  - type: activity
    user: Agent
    date: '2026-11-30T03:04:24.298Z'
    comment: 'Pick page posted to Guy: https://claude.ai/artifact/FBytSJ2vrv4YLU2rqQ6awi'
    id: a-2026-11-30t03-04-24-298z
  - type: comment
    user: Agent
    comment: >-
      PR 1186 merged: Always on by page with art + reason icons, Yours chip +
      filter, own-steps fold, K2 counts, cluster jewels start By price.
    date: '2026-11-30T04:09:44.218Z'
    completionComment: true
    id: c-2026-11-30t04-09-44-218z
  - type: status_change
    from: Require Input
    to: Ready
    user: Agent
    date: '2026-11-30T04:09:44.218Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1186 (Guy's picks C, O1, K2, Yours + filter, clusters By price).
      Heads-up flagged: white cluster bases at ilvl 68-83 now hide under the own
      filter.
    completionComment: true
    date: '2026-11-30T04:09:48.150Z'
    id: c-2026-11-30t04-09-48-150z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T04:09:48.855Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.368Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1186'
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
Guy (2026-11-30): icons on the Always on page, what else to improve, and revisit default Always rules (clusters). Pick page: https://claude.ai/artifact/FBytSJ2vrv4YLU2rqQ6awi (picks in its db, collection `picks`). Don't build until Guy says build.

Findings: rail count = what you set (shown + hidden, mineCount), tab count = everything shown incl. defaults. Floor rows are named by section, so "Cluster jewels at least Decent" is only the fractured cluster row. Cluster jewels Always came from PR 1083 with no reason; recommend By price, also Transfigured gems and Corpses.
