---
id: WOKEPOET-776
title: Unify Alt+F and Loot editor (audit)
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
    date: '2026-11-30T05:03:43.906Z'
    comment: Created ticket.
    id: a-2026-11-30t05-03-43-906z
  - type: activity
    user: Agent
    date: '2026-11-30T05:03:43.906Z'
    comment: Created as subtask of WOKEPOET-649.
    id: a-2026-11-30t05-03-43-906z
  - type: activity
    user: claude-code@GUY-PC
    date: '2026-11-30T06:36:42.055Z'
    comment: Claimed by claude-code@GUY-PC
    id: a-2026-11-30t06-36-42-055z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@GUY-PC
    date: '2026-11-30T06:36:42.055Z'
  - type: activity
    user: Agent
    date: '2026-11-30T06:36:43.396Z'
    comment: >-
      Kit merged in PR 1196 (label-bar ruler, 12|1 needles, Price bias chip,
      flags, look box, Show it chip, W1 words, (i) per part; plus the By price
      over an Always section fix). Normal maps rows in PR 1195. Still to do:
      layouts A / G1 / L1 (PR3) and the Normal maps modes + tier slider PR.
    id: a-2026-11-30t06-36-43-396z
  - type: comment
    user: Agent
    comment: >-
      All built and merged: kit #1196, Normal maps rows #1195, map modes + tier
      slider #1197, layouts A/G1/L1 #1198.
    date: '2026-11-30T07:02:41.990Z'
    completionComment: true
    id: c-2026-11-30t07-02-41-990z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-30T07:02:41.990Z'
  - type: comment
    user: Agent
    comment: >-
      Alt+F + Loot kit shipped in four PRs: #1196 kit (label-bar ruler, 12|1
      needles, Price bias chip, flags, look box, Show it chip, W1 words, (i) per
      part, plus By price over an Always section incl. gems), #1195 Normal maps
      rows per tier, #1197 Normal maps Show it + tier slider on the map card,
      #1198 layouts A/G1/L1 (rule path every level, one row line, editor footer,
      row editor = card body, score card frame). Open: the section-level look
      box sends you to the Loot tab (section looks only carry colour and icon).
    completionComment: true
    date: '2026-11-30T07:03:22.371Z'
    id: c-2026-11-30t07-03-22-371z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-30T07:03:23.451Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.280Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1198'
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
Audit and picks page: https://claude.ai/artifact/Q5dmbbAmHHYL6rB26oH6Fq, 8 picks waiting on Guy.
