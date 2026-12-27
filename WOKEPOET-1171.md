---
id: WOKEPOET-1171
title: 'Native port 5: Ctrl + Space search and Item lookup'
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
    date: '2026-12-24T15:05:17.644Z'
    comment: Created ticket.
    id: a-2026-12-24t15-05-17-644z
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:26.047Z'
    comment: >-
      Board check 28 Dec 2026. Native draws this itself since 2.0.0 (26 Dec
      2026), in every game it belongs to, and the list of what native lacks
      (spike/native/GAPS.md) has nothing missing.
    completionComment: true
    id: c-2026-12-27t23-08-26-047z
  - type: status_change
    from: Backlog
    to: Done
    user: Agent
    date: '2026-12-27T23:08:26.048Z'
needsAction: null
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150, follows WOKEPOET-1160. Today these are Vue pages in WebView2.

**Why:** it is opened by a key and should appear at once, like the price check. It is also the biggest page.

**Size today:** `search` about 16,400 lines, `item-lookup` 600, `item-check` 400 (under `renderer/src/web/woke`).

**Already native:** item data, prices, tooltips and the item finder of the loot filter window.

**To port, in steps:** the box with its ranking and item results; prices and tooltips on the rows; answers from the other tools; sums and filters typed in words. Each step can ship with the rest still opening the page.

**Done when:** the same typed searches give the same first results as today's app in PoE 1 and PoE 2, and it opens faster than today.
