---
id: WOKEPOET-1178
title: 'Native port 12: Atlas, Mechanics, jewels and the remaining small tools'
status: Done
priority: None
effort: XL
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Agent
type: feature
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-24T15:05:23.967Z'
    comment: Created ticket.
    id: a-2026-12-24t15-05-23-967z
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:26.251Z'
    comment: >-
      Board check 28 Dec 2026. Native draws this itself since 2.0.0 (26 Dec
      2026), in every game it belongs to, and the list of what native lacks
      (spike/native/GAPS.md) has nothing missing. WebView2 is left for websites
      and the sign-in.
    completionComment: true
    id: c-2026-12-27t23-08-26-251z
  - type: status_change
    from: Backlog
    to: Done
    user: Agent
    date: '2026-12-27T23:08:26.253Z'
needsAction: null
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150, follows WOKEPOET-1160. Today these are Vue pages in WebView2. They only run while open, so they come last. Split off a ticket per tool when one is started.

**Size today** (lines under `renderer/src/web/woke`): `atlas` 5,150, `megalo` 4,500 with `watchers-eye` 700 and `forbidden` 600, `mechanics` 2,650, `regex-library` 1,800, `challenges` 650, `scrying` 600.

**Notes:**
- Mechanics goes first: it follows the game log.
- Jewel searcher's seed search should move to native threads.
- The embedded websites (poe.re, Challenges, Lab pages) keep needing a browser window. Open it on demand and close it after.

**Done when:** every tool works natively in the games it covers with the same answers as today, and WebView2 is only started for a real website.
