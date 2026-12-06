---
id: WOKEPOET-940
title: Fractured res left out of price check's total res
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
    date: '2026-12-06T01:41:42.038Z'
    comment: Created ticket.
    id: a-2026-12-06t01-41-42-038z
  - type: activity
    user: Agent
    date: '2026-12-06T01:53:08.760Z'
    comment: Updated implementation link.
    id: a-2026-12-06t01-53-08-760z
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1444'
---
Discord bug report (bezrq): a Twilight Regalia with a fractured +47% fire res (T1) and 41% res from other mods showed "+41% total Elemental Resistance". The total left the fractured mod out of its shown number (the search added it back via fracShare). Fix: totals count the fractured mod like the trade site's pseudo totals; the fractured mod still leads on its own row. Branch fix/fractured-res-pseudo.
