---
id: WOKEPOET-976
title: 'Perf check: raise overlay heap budget to 30 MB'
status: In Progress
priority: None
effort: XS
assignee: unassigned
tags:
  - ci
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-13T05:02:30.770Z'
    comment: Created ticket.
---
Heap read 25 MB on every master run (budget 25); PR 1511's master push failed at 25.1 MB. Guy approved raising to 30 MB (thread, 2026-12-13). PR: https://github.com/guybnd/woke-poe-trade/pull/1520
