---
id: WOKEPOET-858
title: 'Sticky steps: items change step only after a lasting price move'
status: In Progress
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: claude-code@guy-pc
parentId: WOKEPOET-856
history:
  - type: activity
    user: Agent
    date: '2026-12-01T09:53:11.156Z'
    comment: Created ticket.
    id: a-2026-12-01t09-53-11-156z
  - type: activity
    user: Agent
    date: '2026-12-01T09:53:11.156Z'
    comment: Created as subtask of WOKEPOET-856.
    id: a-2026-12-01t09-53-11-156z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-01T09:55:34.713Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-01t09-55-34-713z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-01T09:55:34.713Z'
needsAction: null
claim:
  holder: claude-code@guy-pc
  claimedAt: '2026-12-01T09:55:34.713Z'
  expiresAt: '2026-12-01T10:25:34.713Z'
---
> **TL;DR** Guy picked A: a price-driven item moves step only after its price clears the step boundary by 20% up or 50% down and holds about a day. Check first what economy.ts / thin-hold already do; reuse, don't duplicate.
