---
id: WOKEPOET-1169
title: 'Native port 3: Campaign guide, run timer and Lab'
status: Done
priority: None
effort: L
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Agent
type: feature
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-24T15:05:15.714Z'
    comment: Created ticket.
    id: a-2026-12-24t15-05-15-714z
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:25.994Z'
    comment: >-
      Board check 28 Dec 2026. Native draws this itself since 2.0.0 (26 Dec
      2026), in every game it belongs to, and the list of what native lacks
      (spike/native/GAPS.md) has nothing missing.
    completionComment: true
    id: c-2026-12-27t23-08-25-994z
  - type: status_change
    from: Backlog
    to: Done
    user: Agent
    date: '2026-12-27T23:08:25.995Z'
needsAction: null
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150, follows WOKEPOET-1160. Today these are Vue pages in WebView2.

**Why early:** the guide and timer are on screen while you play, so the browser draws over the game the whole time.

**Size today:** `campaign` with the run timer about 5,500 lines, `lab` 550 (under `renderer/src/web/woke`).

**Already native:** area changes from the game log, pinned window placement.

**To port:** guide steps and their progress, the pinned strip, the run timer with splits, the Lab layout picture. The guide text stays the shared data file, not copied into Rust.

**Done when:** the PoE 1 and PoE 2 guides follow the same areas as today's app on a recorded game log, timers match, and nothing of it needs a page.
