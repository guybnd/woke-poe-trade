---
id: WOKEPOET-1174
title: 'Native port 8: Map mods and map check'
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
    date: '2026-12-24T15:05:20.044Z'
    comment: Created ticket.
    id: a-2026-12-24t15-05-20-044z
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:26.148Z'
    comment: >-
      Board check 28 Dec 2026. Native draws this itself since 2.0.0 (26 Dec
      2026), in every game it belongs to, and the list of what native lacks
      (spike/native/GAPS.md) has nothing missing.
    completionComment: true
    id: c-2026-12-27t23-08-26-148z
  - type: status_change
    from: Backlog
    to: Done
    user: Agent
    date: '2026-12-27T23:08:26.150Z'
needsAction: null
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150, follows WOKEPOET-1160. Today it is a Vue page in WebView2.

**Size today:** `renderer/src/web/woke/map-mods`, about 7,900 lines.

**Already native:** reading maps, the ratings and templates used by the price check's map part (`crates/price`, `crates/panel/src/maps.rs`), and the on-screen map reading.

**To port:** the rating lists and profiles, the search text builder for the stash box, the pop-up for a hovered map, the scan results.

**Done when:** the same ratings give the same verdict on the same maps, waystones and tablets as today, one rating changed in either window shows in the other, and both games work.
