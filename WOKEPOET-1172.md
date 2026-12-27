---
id: WOKEPOET-1172
title: 'Native port 6: Net worth'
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
    date: '2026-12-24T15:05:18.169Z'
    comment: Created ticket.
    id: a-2026-12-24t15-05-18-169z
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:26.094Z'
    comment: >-
      Board check 28 Dec 2026. Native draws this itself since 2.0.0 (26 Dec
      2026), in every game it belongs to, and the list of what native lacks
      (spike/native/GAPS.md) has nothing missing.
    completionComment: true
    id: c-2026-12-27t23-08-26-094z
  - type: status_change
    from: Backlog
    to: Done
    user: Agent
    date: '2026-12-27T23:08:26.096Z'
needsAction: null
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150, follows WOKEPOET-1160. Today it is a Vue page in WebView2.

**Why:** the most used big window, and the slow one with large stash tabs.

**Size today:** `renderer/src/web/woke/net-worth`, about 14,100 lines.

**Already native:** stash and character reading, sign-in, the price book, rare item pricing used by the price check.

**To port:** the sums and which price each item counts at, snapshots and their history, then the window: tabs, item lists, charts, sales.

**Done when:** the same saved stash gives the same total and rows as today's app in PoE 1 and PoE 2, old snapshots open, and a quad-heavy stash opens and scrolls without a stall.
