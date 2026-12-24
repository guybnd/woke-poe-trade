---
id: WOKEPOET-1171
title: 'Native port 5: Ctrl + Space search and Item lookup'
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
    date: '2026-12-24T15:05:17.644Z'
    comment: Created ticket.
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150, follows WOKEPOET-1160. Today these are Vue pages in WebView2.

**Why:** it is opened by a key and should appear at once, like the price check. It is also the biggest page.

**Size today:** `search` about 16,400 lines, `item-lookup` 600, `item-check` 400 (under `renderer/src/web/woke`).

**Already native:** item data, prices, tooltips and the item finder of the loot filter window.

**To port, in steps:** the box with its ranking and item results; prices and tooltips on the rows; answers from the other tools; sums and filters typed in words. Each step can ship with the rest still opening the page.

**Done when:** the same typed searches give the same first results as today's app in PoE 1 and PoE 2, and it opens faster than today.
