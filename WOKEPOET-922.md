---
id: WOKEPOET-922
title: >-
  Price check League range: fall back to poe.ninja daily prices when Market has
  none
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - price-check
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-03T04:08:19.042Z'
    comment: Created ticket.
    id: a-2026-12-03t04-08-19-042z
  - type: activity
    user: Agent
    date: '2026-12-03T05:36:57.040Z'
    comment: Updated implementation link.
    id: a-2026-12-03t05-36-57-040z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1421. When the Market has no saved days, the League range
      falls back to poe.ninja's daily prices for this league, read from the
      busiest pair at each day's divine rate. Last league's line now uses the
      same rule. Y-axis labels are no longer clipped in either game. Only a 429
      pauses all requests; a 5xx skips just that item. PriceHistoryChart is now
      lazy, which keeps startup JS at 1630.8 KB, under budget. Tests:
      league-range-ninja (15), price-last-league (30),
      league-range-ninja-fallback.spec (4, PoE 1 + PoE 2).
    date: '2026-12-03T05:37:03.051Z'
    completionComment: true
    id: c-2026-12-03t05-37-03-051z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-03T05:37:03.051Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T05:37:07.452Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.257Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1421'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** If the Market module has no saved prices for an item, the price check's League range draws poe.ninja's own daily prices instead of staying empty. Both games, wherever poe.ninja has the item.

Follow-up to WOKEPOET-912 (PR 1413). Guy picked "Yes, fall back" on 2026-12-03.
