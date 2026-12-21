---
id: WOKEPOET-763
title: Preview label click opens the old tier editor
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
    date: '2026-11-29T14:39:04.405Z'
    comment: Created ticket.
    id: a-2026-11-29t14-39-04-405z
  - type: comment
    user: Agent
    comment: >-
      Guy picked A (2026-11-29 14:44): Preview click opens the item's own row
      like Alt+F Go to rule.
    date: '2026-11-29T14:44:35.586Z'
    id: c-2026-11-29t14-44-35-586z
  - type: status_change
    from: Require Input
    to: In Progress
    user: Agent
    date: '2026-11-29T14:44:35.586Z'
  - type: activity
    user: Agent
    date: '2026-11-29T14:49:05.833Z'
    comment: >-
      Built A on branch preview-click (wt\preview-click): FilterEditor
      openOwn/openOnTab route every own-filter jump; Preview + search box pass
      facts/block so step rules open the item's Loot row via lootPlaceOf. e2e
      test added. Checks + review running. Full NeverSink retirement filed as
      WOKEPOET-764.
    id: a-2026-11-29t14-49-05-833z
  - type: comment
    user: Agent
    comment: >-
      PR 1175 merged after green CI: own-filter jumps (Preview labels, search,
      Jewels, Gear ranks, Alt+F) open the item's own row, never the old Rules
      page.
    date: '2026-11-29T16:08:53.787Z'
    completionComment: true
    id: c-2026-11-29t16-08-53-787z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-11-29T16:08:53.787Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1175 (pick A + other paths closed). Leftover: Alt+F on an own
      item rule with no resolved row shows a toast. Full retirement in
      WOKEPOET-764.
    completionComment: true
    date: '2026-11-29T16:08:58.175Z'
    id: c-2026-11-29t16-08-58-175z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T16:08:58.597Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.440Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1175'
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
Clicking a Preview label (or right-click › Open) on our own filter lands on the hidden Rules page (old NeverSink tier editor). Cause: FilterEditor.vue openRule → goTo always sets tab='rules'; Alt+F's routing to Loot/Gear rows isn't used. Same dead path from search box, Jewels, Gear ranks, Alt+F "Show this rule in the editor" for levelling/safety/build.

Pick page: https://claude.ai/artifact/PrfodzUqcu4PKHkTFrngRB (A item's row, rec; B Alt+F card; C inline panel; plus retire other paths). Waiting on Guy's pick and "build".
