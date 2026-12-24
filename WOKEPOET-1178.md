---
id: WOKEPOET-1178
title: 'Native port 12: Atlas, Mechanics, jewels and the remaining small tools'
status: Backlog
priority: None
effort: XL
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Claude (connector)
type: feature
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-24T15:05:23.967Z'
    comment: Created ticket.
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150, follows WOKEPOET-1160. Today these are Vue pages in WebView2. They only run while open, so they come last. Split off a ticket per tool when one is started.

**Size today** (lines under `renderer/src/web/woke`): `atlas` 5,150, `megalo` 4,500 with `watchers-eye` 700 and `forbidden` 600, `mechanics` 2,650, `regex-library` 1,800, `challenges` 650, `scrying` 600.

**Notes:**
- Mechanics goes first: it follows the game log.
- Jewel searcher's seed search should move to native threads.
- The embedded websites (poe.re, Challenges, Lab pages) keep needing a browser window. Open it on demand and close it after.

**Done when:** every tool works natively in the games it covers with the same answers as today, and WebView2 is only started for a real website.
