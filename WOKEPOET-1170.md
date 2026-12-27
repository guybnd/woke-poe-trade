---
id: WOKEPOET-1170
title: 'Native port 4: Market with its alerts, and the small price tools'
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
    date: '2026-12-24T15:05:16.675Z'
    comment: Created ticket.
    id: a-2026-12-24t15-05-16-675z
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:26.040Z'
    comment: >-
      Board check 28 Dec 2026. Native draws this itself since 2.0.0 (26 Dec
      2026), in every game it belongs to, and the list of what native lacks
      (spike/native/GAPS.md) has nothing missing.
    completionComment: true
    id: c-2026-12-27t23-08-26-040z
  - type: status_change
    from: Backlog
    to: Done
    user: Agent
    date: '2026-12-27T23:08:26.042Z'
needsAction: null
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150, follows WOKEPOET-1160. Today these are Vue pages in WebView2.

**Why early:** price alerts and the price history are kept by a page that must stay loaded.

**Size today:** `market` about 3,800 lines, `scarab-flip` 2,050, `stacked-decks` 1,900, `disenchant` 900 (under `renderer/src/web/woke`).

**Already native:** the poe.ninja price book, rates, daily prices and the price chart (`crates/net`, `crates/panel`).

**To port:** alerts and saved price days first, then Market, then the three smaller tools, which are mostly one table each.

**Done when:** alerts fire with no page loaded, saved price days carry over, and the tables match today's numbers in each game that has the tool.
