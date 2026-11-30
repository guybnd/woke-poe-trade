---
id: WOKEPOET-801
title: 'PoE 2: import GGG''s passive tree export (tree + ascendancies)'
status: Todo
priority: None
effort: S
assignee: unassigned
tags:
  - feature
createdBy: Agent
updatedBy: Event Horizon
parentId: WOKEPOET-729
history:
  - type: activity
    user: Agent
    date: '2026-11-30T14:49:44.994Z'
    comment: Created ticket.
    id: a-2026-11-30t14-49-44-994z
  - type: activity
    user: Agent
    date: '2026-11-30T14:49:44.994Z'
    comment: Created as subtask of WOKEPOET-729.
    id: a-2026-11-30t14-49-44-994z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-11-30T14:49:48.245Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-11-30t14-49-48-245z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-11-30T14:49:48.245Z'
  - type: activity
    user: Agent
    date: '2026-11-30T14:53:13.833Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1235 open; adversarial
      review and CI running.
    id: a-2026-11-30t14-53-13-833z
  - type: activity
    user: Event Horizon
    date: '2026-11-30T15:21:31.043Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-11-30t15-21-31-043z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-11-30T15:21:34.134Z'
needsAction: null
---
Groundwork for PoE 2 PoB builds (WOKEPOET-735). Repeatable script reading grindinggear/poe2-skilltree-export data.json → renderer/public/data/poe2/passive-tree.json, plus a PoE 2-only loader in renderer/src/assets/data/poe2/. No UI. PoE 1 untouched.
