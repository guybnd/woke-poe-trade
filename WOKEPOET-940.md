---
id: WOKEPOET-940
title: Fractured res left out of price check's total res
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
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
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1444: on a fractured item, price check totals count the
      fractured mod (88% not 41% on the reported Twilight Regalia), matching the
      trade site. Fractured mod still leads on its own row. Tested PoE 1 + PoE
      2.
    date: '2026-12-06T02:03:37.756Z'
    completionComment: true
    id: c-2026-12-06t02-03-37-756z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-06T02:03:37.756Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-06T02:03:45.848Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.024Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1444'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Discord bug report (bezrq): a Twilight Regalia with a fractured +47% fire res (T1) and 41% res from other mods showed "+41% total Elemental Resistance". The total left the fractured mod out of its shown number (the search added it back via fracShare). Fix: totals count the fractured mod like the trade site's pseudo totals; the fractured mod still leads on its own row. Branch fix/fractured-res-pseudo.
