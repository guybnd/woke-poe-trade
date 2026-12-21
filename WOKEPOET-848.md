---
id: WOKEPOET-848
title: 'Tier table missing on pair, hybrid, veiled and crafted mods'
status: Released
priority: Medium
effort: None
assignee: unassigned
tags:
  - price-check
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T08:27:10.526Z'
    comment: Created ticket.
    id: a-2026-12-01t08-27-10-526z
  - type: activity
    user: Agent
    date: '2026-12-01T08:44:46.128Z'
    comment: Updated implementation link.
    id: a-2026-12-01t08-44-46-128z
  - type: comment
    user: Agent
    comment: >-
      PR 1333 merged: tier table on pair, hybrid, Jun's/influence/Delve/Temple,
      crafted mods; raised note; copy-range fallback; PoE 2 desecrated.
    date: '2026-12-01T08:44:47.415Z'
    completionComment: true
    id: c-2026-12-01t08-44-47-415z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T08:44:47.415Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T08:44:47.924Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.148Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1333'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Guy's Manifold Ring: most mod rows showed no tier table. Causes: Adds # to # pairs, hybrids, Jun's veiled mods (not in data), bench crafts skipped. Fix in PR https://github.com/guybnd/woke-poe-trade/pull/1333 (PoE 1 + PoE 2).
