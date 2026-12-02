---
id: WOKEPOET-885
title: Own PoE 2 item and stat data instead of Exiled Exchange 2 (before 1.0)
status: Todo
priority: High
effort: L
assignee: unassigned
tags:
  - data
  - poe2
createdBy: Agent
updatedBy: Agent
parentId: WOKEPOET-880
history:
  - type: activity
    user: Agent
    date: '2026-12-02T05:12:14.202Z'
    comment: Created ticket.
  - type: activity
    user: Agent
    date: '2026-12-02T05:12:14.202Z'
    comment: Created as subtask of WOKEPOET-880.
    id: a-2026-12-02t05-12-14-202z
---
renderer/public/data/poe2/en (items.ndjson, stats.ndjson, client_strings) comes from Exiled Exchange 2 (refresh-poe2-data.mjs). Build it ourselves from repoe-fork poe2 exports + the trade2 sync (scripts/poe2-trade-sync.mjs) so PoE 2 1.0 (Dec 11) doesn't wait on their update. Diff test vs today's files (every item and stat present, same refs/ids, same trade ids); parse every PoE 2 fixture item before/after with identical results; bump data version. Separate PR.
