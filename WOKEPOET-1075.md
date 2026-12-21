---
id: WOKEPOET-1075
title: >-
  One price formatter: hand-rolled c/ex/div, orb toggles, divine cutoffs,
  listings
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - feature
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-1071
history:
  - type: activity
    user: Agent
    date: '2026-12-19T04:56:40.365Z'
    comment: Created ticket.
    id: a-2026-12-19t04-56-40-365z
  - type: activity
    user: Agent
    date: '2026-12-19T04:56:40.365Z'
    comment: Created as subtask of WOKEPOET-1071.
    id: a-2026-12-19t04-56-40-365z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-19T08:53:30.126Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-19t08-53-30-126z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-19T08:53:30.126Z'
  - type: activity
    user: Agent
    date: '2026-12-19T09:09:08.448Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1717 open: shared price
      text helper, one worth-a-divine cutoff, poe.ninja card and Market windows
      follow the pick, trade listings show your unit dimmed. Net worth / Sales /
      Session analytics switches split to WOKEPOET-1080 (question for Guy).
    id: a-2026-12-19t09-09-08-448z
  - type: activity
    user: Event Horizon
    date: '2026-12-19T09:24:34.932Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-19t09-24-34-932z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-19T09:24:36.702Z'
  - type: activity
    user: Agent
    date: '2026-12-19T09:58:39.137Z'
    comment: Updated implementation link.
    id: a-2026-12-19t09-58-39-137z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1717: one divine cutoff everywhere, per-window orb toggles
      gone (right-click any price), listings show your unit dimmed beside the
      listed price. Tested PoE 1 and PoE 2.
    date: '2026-12-19T09:58:40.307Z'
    completionComment: true
    id: c-2026-12-19t09-58-40-307z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-19T09:58:40.307Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T09:58:42.071Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.547Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1717'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** About 30 places that write "c"/"ex"/"div" by hand go through the shared formatter, so the unit pick reaches them. The per-window orb toggles go (WOrbToggle, net-worth tableUnits, ninjaCheapUnit, salesUnit). The three "worth a divine" cutoffs become one. Trade listings show the seller's currency with the player's unit dimmed beside it (pick listings A).
