---
id: WOKEPOET-868
title: 'PoE 1 loot filter strictness test: ~2,500 real items labelled per level'
status: In Progress
priority: High
effort: None
assignee: unassigned
tags:
  - loot-filter
  - tests
createdBy: Agent
updatedBy: Agent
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
---
CI test (filter-strictness-corpus.test.ts): drop corpus (1,252, T16) + campaign set (1,251, Act 1 to yellow maps) labelled with the strictest level each should show at; each level Soft..Uber plus checked exactly, counts shrink each step. 27 misses as open questions on pick page https://claude.ai/artifact/Rq3KdwVKJkQc8wDLhFKaoM (Blessed/Regal levelling, Soft currency/cards in maps, 6-link and 5-link/6-socket on weak bases). Release waits on this.
