---
id: WOKEPOET-942
title: Trade allowance meter with usage breakdown
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-661
history:
  - type: activity
    user: Agent
    date: '2026-12-08T06:33:29.984Z'
    comment: Created ticket.
    id: a-2026-12-08t06-33-29-984z
  - type: activity
    user: Agent
    date: '2026-12-08T06:33:29.984Z'
    comment: Created as subtask of WOKEPOET-661.
    id: a-2026-12-08t06-33-29-984z
  - type: activity
    user: Agent
    date: '2026-12-08T09:02:45.663Z'
    comment: Updated implementation link.
    id: a-2026-12-08t09-02-45-663z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1448: Net worth meter, price check bar past 50%, hover card
      by tool and item type, PoE 2 Exclude + Pause sync, lockout says why. PoE 1
      + PoE 2 tested. Delivered page:
      https://claude.ai/artifact/PFqG4KJkrDv5233aqAiNwE
    date: '2026-12-08T09:03:08.765Z'
    completionComment: true
    id: c-2026-12-08t09-03-08-765z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-08T09:03:08.765Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-08T09:03:11.426Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.999Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1448'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Show the trade site's allowance in the app (price checks + PoE 2 stash sync together, both games), with a usage breakdown.

Builds on the store shipped with WOKEPOET-941 (PoE 2 stash sync): `main/src/woke/trade-allowance.ts`, op `trade-allowance` and woke-event topic `trade-allowance` (type `WokeTradeAllowance` in `ipc/woke-ops.ts`).

Design: https://claude.ai/artifact/9pby2na2DsGGrkAKdQ6urj (owned by the "Show trade allowance in the app" thread).

Related: WOKEPOET-941.
