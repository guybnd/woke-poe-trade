---
id: WOKEPOET-763
title: Preview label click opens the old tier editor
status: Require Input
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
---
Clicking a Preview label (or right-click › Open) on our own filter lands on the hidden Rules page (old NeverSink tier editor). Cause: FilterEditor.vue openRule → goTo always sets tab='rules'; Alt+F's routing to Loot/Gear rows isn't used. Same dead path from search box, Jewels, Gear ranks, Alt+F "Show this rule in the editor" for levelling/safety/build.

Pick page: https://claude.ai/artifact/PrfodzUqcu4PKHkTFrngRB (A item's row, rec; B Alt+F card; C inline panel; plus retire other paths). Waiting on Guy's pick and "build".
