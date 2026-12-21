---
id: WOKEPOET-757
title: 'Alt+F card: size cut ignored, Can be says Decent while filter hides'
status: Released
priority: Medium
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-11-29T11:59:51.600Z'
    comment: Created ticket.
    id: a-2026-11-29t11-59-51-600z
  - type: activity
    user: Agent
    date: '2026-11-29T12:03:20.379Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1164 open; review
      findings fixed; waiting on CI.
    id: a-2026-11-29t12-03-20-379z
  - type: comment
    user: Agent
    comment: >-
      PR 1164 merged: card uses the scaled size cut, Can be steps follow it,
      Size cut line, hover names who turns steps off.
    date: '2026-11-29T12:10:15.202Z'
    completionComment: true
    id: c-2026-11-29t12-10-15-202z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T12:10:15.202Z'
  - type: comment
    user: Agent
    comment: Merged in PR 1164 (d53fcc74).
    completionComment: true
    date: '2026-11-29T12:10:18.598Z'
    id: c-2026-11-29t12-10-18-598z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T12:10:23.361Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.579Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1164'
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
Flesh and Spirit Ironscale Gauntlets ~5c avg: Can be says 5c Decent, card says Hidden. Filter is right: Strict+ size cut makes a 2x2 count 75% (3.75c → Normal), and Uniques has Small and Normal off. Card's Can be rows and needle used unscaled settings (no sizeOn). Fix: card uses scaled settings for the cut, Can be steps use it, a Size cut line says why, hover names the page that turns steps off.
