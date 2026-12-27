---
id: WOKEPOET-1168
title: 'Native port 2: Sessions, deaths and Boss runs windows'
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
    date: '2026-12-24T15:05:14.805Z'
    comment: Created ticket.
    id: a-2026-12-24t15-05-14-805z
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:25.986Z'
    comment: >-
      Board check 28 Dec 2026. Native draws this itself since 2.0.0 (26 Dec
      2026), in every game it belongs to, and the list of what native lacks
      (spike/native/GAPS.md) has nothing missing.
    completionComment: true
    id: c-2026-12-27t23-08-25-986z
  - type: status_change
    from: Backlog
    to: Done
    user: Agent
    date: '2026-12-27T23:08:25.988Z'
needsAction: null
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150, follows WOKEPOET-1160. Today these are Vue pages in WebView2.

**Why early:** they record while you play, so part of the page has to stay loaded.

**Size today:** `session-story` about 2,200 lines, `analytics` 1,650, `death-recap` 1,050, `boss-runs` 3,550 (all under `renderer/src/web/woke`).

**Already native:** the game log, sessions and stash reading in `crates/background`.

**To port:** whatever each page still records or works out by itself first, then the windows: session story, charts, the death recap, boss run timing and drops.

**Done when:** sessions, deaths and boss runs are recorded in PoE 1 and PoE 2 with no page loaded, old saved data still opens, and results match today's app on the same game log.
