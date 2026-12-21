---
id: WOKEPOET-839
title: >-
  PoE 2: idea picks B builds (omen siblings, unit switch, exchange on price
  card, Juice tab, Trials tab)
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
    date: '2026-12-01T03:02:58.045Z'
    comment: Created ticket.
    id: a-2026-12-01t03-02-58-045z
  - type: comment
    user: Agent
    comment: 'All five B builds merged: PRs 1306, 1309, 1312, 1313, 1314.'
    date: '2026-12-01T03:37:01.423Z'
    completionComment: true
    id: c-2026-12-01t03-37-01-423z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T03:37:01.423Z'
  - type: comment
    user: Agent
    comment: >-
      Merged Guy's B picks: 1306 omen siblings on price check, 1309 one
      exalt/chaos switch, 1312 exchange pairs on the price card, 1313 Juice tab,
      1314 Trials tab with own ratings.
    completionComment: true
    date: '2026-12-01T03:37:01.829Z'
    id: c-2026-12-01t03-37-01-829z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T03:37:13.564Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.277Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1314'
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
Guy's B picks on https://claude.ai/artifact/8P9wpZRvimBnvPMEYtTKnb. PRs: 1306 omen siblings (merged), 1309 small unit switch (merged), 1312 exchange pairs on price card, 1313 Juice tab, 1314 Trials tab.
