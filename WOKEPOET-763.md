---
id: WOKEPOET-763
title: Preview label click opens the old tier editor
status: In Progress
priority: Medium
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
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
needsAction: null
---
Clicking a Preview label (or right-click › Open) on our own filter lands on the hidden Rules page (old NeverSink tier editor). Cause: FilterEditor.vue openRule → goTo always sets tab='rules'; Alt+F's routing to Loot/Gear rows isn't used. Same dead path from search box, Jewels, Gear ranks, Alt+F "Show this rule in the editor" for levelling/safety/build.

Pick page: https://claude.ai/artifact/PrfodzUqcu4PKHkTFrngRB (A item's row, rec; B Alt+F card; C inline panel; plus retire other paths). Waiting on Guy's pick and "build".
