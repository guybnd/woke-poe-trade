---
id: WOKEPOET-868
title: 'PoE 1 loot filter strictness test: ~2,500 real items labelled per level'
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - loot-filter
  - tests
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T14:12:37.996Z'
    comment: Created ticket.
    id: a-2026-12-01t14-12-37-996z
  - type: activity
    user: Agent
    date: '2026-12-01T14:13:29.310Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1354 open. Pick page (4
      misses): https://claude.ai/artifact/Rq3KdwVKJkQc8wDLhFKaoM
    id: a-2026-12-01t14-13-29-310z
  - type: activity
    user: Agent
    date: '2026-12-01T16:36:42.231Z'
    comment: Updated implementation link.
    id: a-2026-12-01t16-36-42-231z
  - type: comment
    user: Agent
    comment: >-
      Shipped: strictness corpus test (PR 1354) and Guy's tuning (PR 1363): Soft
      hides almost nothing, currency through Strict, link/socket/rare pins by
      level, campaign gear by Strictness, Strict cards <2c/uniques <5c, shard
      pricing and Foulborn hide fixes, NeverSink 8.21.2 yardstick per item.
    date: '2026-12-01T16:36:43.722Z'
    completionComment: true
    id: c-2026-12-01t16-36-43-722z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T16:36:43.722Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T16:36:44.284Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.939Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1363'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
CI test (filter-strictness-corpus.test.ts): drop corpus (1,252, T16) + campaign set (1,251, Act 1 to yellow maps) labelled with the strictest level each should show at; each level Soft..Uber plus checked exactly, counts shrink each step. 27 misses as open questions on pick page https://claude.ai/artifact/Rq3KdwVKJkQc8wDLhFKaoM (Blessed/Regal levelling, Soft currency/cards in maps, 6-link and 5-link/6-socket on weak bases). Release waits on this.
