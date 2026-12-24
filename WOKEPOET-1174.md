---
id: WOKEPOET-1174
title: 'Native port 8: Map mods and map check'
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
    date: '2026-12-24T15:05:20.044Z'
    comment: Created ticket.
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150, follows WOKEPOET-1160. Today it is a Vue page in WebView2.

**Size today:** `renderer/src/web/woke/map-mods`, about 7,900 lines.

**Already native:** reading maps, the ratings and templates used by the price check's map part (`crates/price`, `crates/panel/src/maps.rs`), and the on-screen map reading.

**To port:** the rating lists and profiles, the search text builder for the stash box, the pop-up for a hovered map, the scan results.

**Done when:** the same ratings give the same verdict on the same maps, waystones and tablets as today, one rating changed in either window shows in the other, and both games work.
