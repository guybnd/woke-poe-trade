---
id: WOKEPOET-874
title: 'PoE 2 loot filter: per-level test against NeverSink 2, own filter tuned to it'
status: Released
priority: Medium
effort: None
assignee: unassigned
tags:
  - loot-filter
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T18:26:01.307Z'
    comment: Created ticket.
    id: a-2026-12-01t18-26-01-307z
  - type: activity
    user: Agent
    date: '2026-12-01T18:26:05.174Z'
    comment: Updated implementation link.
    id: a-2026-12-01t18-26-05-174z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1373: PoE 2 per-level test (15,960 items vs NeverSink 2
      0.10.4a) and own2 tuned (price floors Strict/VS, gold from VS, uncut and
      low waystones from Uber, levelling plain gear from Strict, quality
      charms/flasks through VS).
    date: '2026-12-01T18:26:06.764Z'
    completionComment: true
    id: c-2026-12-01t18-26-06-764z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T18:26:06.764Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T18:26:07.414Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.730Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1373'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Guy 2026-12-02: same per-level checks for PoE 2, tune the default. PR https://github.com/guybnd/woke-poe-trade/pull/1373 (merged): poe2-strictness-corpus.test.ts (15,960 PoE 2 items, 5 area levels), own2.ts Tune2 set, tuned to 9,419 item-levels from NeverSink 2.
