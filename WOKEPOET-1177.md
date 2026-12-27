---
id: WOKEPOET-1177
title: >-
  Native port 11: results of on-screen reads (essence, expedition, soul cores,
  Wickerman)
status: Done
priority: None
effort: M
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Agent
type: feature
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-24T15:05:22.922Z'
    comment: Created ticket.
    id: a-2026-12-24t15-05-22-922z
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:26.205Z'
    comment: >-
      Board check 28 Dec 2026. Native draws this itself since 2.0.0 (26 Dec
      2026), in every game it belongs to, and the list of what native lacks
      (spike/native/GAPS.md) has nothing missing.
    completionComment: true
    id: c-2026-12-27t23-08-26-205z
  - type: status_change
    from: Backlog
    to: Done
    user: Agent
    date: '2026-12-27T23:08:26.206Z'
needsAction: null
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150, follows WOKEPOET-1159. Today these windows are Vue pages in WebView2.

**Why:** the reads themselves are already native and many times faster; the page is now most of the wait between the key press and the answer.

**Size today:** `runeshape` (Expedition Solver) about 1,550 lines, `essence-scan` 800, `soul-cores` 700, `wickerman` 850 (under `renderer/src/web/woke`).

**Already native:** the text and icon reading, the marks over the game, the prices.

**Done when:** each result window is native in the game it belongs to, shows the same picks as today for the same saved screenshots, and the whole way from key press to answer is measured faster than today.
