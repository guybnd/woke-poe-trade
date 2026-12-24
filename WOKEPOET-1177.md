---
id: WOKEPOET-1177
title: >-
  Native port 11: results of on-screen reads (essence, expedition, soul cores,
  Wickerman)
status: Backlog
priority: None
effort: M
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Claude (connector)
type: feature
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-24T15:05:22.922Z'
    comment: Created ticket.
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150, follows WOKEPOET-1159. Today these windows are Vue pages in WebView2.

**Why:** the reads themselves are already native and many times faster; the page is now most of the wait between the key press and the answer.

**Size today:** `runeshape` (Expedition Solver) about 1,550 lines, `essence-scan` 800, `soul-cores` 700, `wickerman` 850 (under `renderer/src/web/woke`).

**Already native:** the text and icon reading, the marks over the game, the prices.

**Done when:** each result window is native in the game it belongs to, shows the same picks as today for the same saved screenshots, and the whole way from key press to answer is measured faster than today.
