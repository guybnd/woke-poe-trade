---
id: WOKEPOET-846
title: 'Gear page: hovering rows lags'
status: In Progress
priority: High
effort: None
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-01T05:08:16.035Z'
    comment: Created ticket.
---
Guy 2026-12-01: hovering the lines on the Gear page feels laggy.

Cause: ScoreRow's hover icon to tick box swap used display (and a brightness filter added on hover). Inside the packed CSS columns (PR 1318) any of those relayouts the whole multicol: ~16-24 ms each way per hover in the overlay. Visibility swap and an always-on filter: ~0.1 ms (synthetic multicol test in the live overlay over CDP). Branch gear-hover.
