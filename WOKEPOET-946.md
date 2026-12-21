---
id: WOKEPOET-946
title: PoE 2 day-one prices for 1.0 launch
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-11T05:19:00.474Z'
    comment: Created ticket.
    id: a-2026-12-11t05-19-00-474z
  - type: activity
    user: Agent
    date: '2026-12-11T06:22:39.873Z'
    comment: Updated implementation link.
    id: a-2026-12-11t06-22-39-873z
  - type: comment
    user: Agent
    comment: >-
      PR 1457 merged. PoE 2 day-one prices: 1,280 items at Forbidden Rites'
      first-days price, plus 44 NeverSink 2 tier estimates, for 1.0's first
      week. Marked as an estimate in the price check, used by Net worth and the
      own PoE 2 filter, and shipped in the live data download.
    date: '2026-12-11T06:22:41.351Z'
    completionComment: true
    id: c-2026-12-11t06-22-41-351z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-11T06:22:41.351Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-11T06:22:41.848Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.909Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1457'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Port PoE 1's day-1 prices to PoE 2 before 1.0 (12 Dec 06:00 AEDT). Items that existed in 0.5 (Forbidden Rites) get their price from 0.5's first days on poe.ninja; items 0.5 never priced get a NeverSink 2 tier estimate. Marked as estimates; poe.ninja's real price replaces them per item. Feeds price check, Net worth and the own PoE 2 filter (shadow). Branch poe2-day1-prices, worktree wt\poe2-day1.
