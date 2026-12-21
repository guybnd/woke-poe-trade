---
id: WOKEPOET-1133
title: >-
  Prefix/suffix audit: fix wrong sides across Craft, price check, tooltips, mod
  data
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-20T15:23:39.610Z'
    comment: Created ticket.
    id: a-2026-12-20t15-23-39-610z
  - type: comment
    user: Agent
    comment: >-
      PR 1781 merged: Abyss essence prefix-or-suffix data + tooltip, stale Delve
      suffix row removed, 9 Craft and 10 price check/tooltip side fixes, tests
      in both games.
    date: '2026-12-20T15:23:52.914Z'
    completionComment: true
    id: c-2026-12-20t15-23-52-914z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-20T15:23:52.914Z'
  - type: activity
    user: Agent
    date: '2026-12-20T15:23:59.940Z'
    comment: Updated implementation link.
    id: a-2026-12-20t15-23-59-940z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-20T15:24:00.592Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:01.913Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1781'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Guy found Perfect Essence of Command under Prefixes (grid fixed in #1778) and asked to check everything. Audit of every prefix/suffix label + every shipped mod file vs game files (PoE 1 3.30.0.9.2, PoE 2 1.0.0.5.3). Fixed in PR 1781: Essence of the Abyss either side, stale Delve suffix, 9 Craft + 10 price check/tooltip fixes. Thread: cmsg_01TFAVQEVFL8KKQ8fhVfpfJo1syYkZyJezb6nnw2dPYnFs
