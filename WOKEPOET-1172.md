---
id: WOKEPOET-1172
title: 'Native port 6: Net worth'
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
    date: '2026-12-24T15:05:18.169Z'
    comment: Created ticket.
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150, follows WOKEPOET-1160. Today it is a Vue page in WebView2.

**Why:** the most used big window, and the slow one with large stash tabs.

**Size today:** `renderer/src/web/woke/net-worth`, about 14,100 lines.

**Already native:** stash and character reading, sign-in, the price book, rare item pricing used by the price check.

**To port:** the sums and which price each item counts at, snapshots and their history, then the window: tabs, item lists, charts, sales.

**Done when:** the same saved stash gives the same total and rows as today's app in PoE 1 and PoE 2, old snapshots open, and a quad-heavy stash opens and scrolls without a stall.
