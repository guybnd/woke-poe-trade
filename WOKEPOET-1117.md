---
id: WOKEPOET-1117
title: PoE 2 Megalomaniac search uses explicit instead of enchant stat
status: Released
priority: None
effort: XS
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-20T01:26:54.963Z'
    comment: Created ticket.
    id: a-2026-12-20t01-26-54-963z
  - type: activity
    user: Agent
    date: '2026-12-20T01:56:25.692Z'
    comment: Updated implementation link.
    id: a-2026-12-20t01-56-25-692z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1754: PoE 2 Megalomaniac search sends "Allocates #" as
      enchant.stat_2954116742 (trade lists its notables as enchants). PoE 1
      unchanged (explicit only). Unit test fails on master, passes on branch;
      e2e pins the enchant id.
    date: '2026-12-20T01:56:31.155Z'
    completionComment: true
    id: c-2026-12-20t01-56-31-155z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-20T01:56:31.155Z'
  - type: comment
    user: Agent
    comment: Merged as c4bbac46e.
    date: '2026-12-20T01:56:37.914Z'
    completionComment: true
    id: c-2026-12-20t01-56-37-914z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-20T01:56:37.914Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.178Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1754'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** The Jewel searcher's PoE 2 Megalomaniac search sent "Allocates #" as an explicit mod; trade lists Megalomaniac notables as enchants. Switched to enchant.stat_2954116742.

PR: https://github.com/guybnd/woke-poe-trade/pull/1754
