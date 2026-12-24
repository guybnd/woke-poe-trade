---
id: WOKEPOET-1169
title: 'Native port 3: Campaign guide, run timer and Lab'
status: Backlog
priority: None
effort: L
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Claude (connector)
type: feature
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-24T15:05:15.714Z'
    comment: Created ticket.
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150, follows WOKEPOET-1160. Today these are Vue pages in WebView2.

**Why early:** the guide and timer are on screen while you play, so the browser draws over the game the whole time.

**Size today:** `campaign` with the run timer about 5,500 lines, `lab` 550 (under `renderer/src/web/woke`).

**Already native:** area changes from the game log, pinned window placement.

**To port:** guide steps and their progress, the pinned strip, the run timer with splits, the Lab layout picture. The guide text stays the shared data file, not copied into Rust.

**Done when:** the PoE 1 and PoE 2 guides follow the same areas as today's app on a recorded game log, timers match, and nothing of it needs a page.
