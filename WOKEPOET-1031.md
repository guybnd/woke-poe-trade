---
id: WOKEPOET-1031
title: 'PoE 2 exceptional uniques: corrupted extra socket counts ×12'
status: Released
priority: Medium
effort: S
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-16T13:06:25.859Z'
    comment: Created ticket.
    id: a-2026-12-16t13-06-25-859z
  - type: activity
    user: Agent
    date: '2026-12-16T13:08:40.940Z'
    comment: Updated implementation link.
    id: a-2026-12-16t13-08-40-940z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1631: a corrupted unique with a socket more than its class
      rolls counts ×12 (own box on PoE 2's Uniques page); uncorrupted stays ×25.
      Guy's corrupted 3-socket Briskwrap now shows at Strict and Uber (test with
      his copy). Filter grows by 6 rules / ~3k chars (0.05%). CI green.
    date: '2026-12-16T13:41:45.272Z'
    completionComment: true
    id: c-2026-12-16t13-41-45-272z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-16T13:41:45.272Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-16T13:48:22.179Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:05.233Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1631'
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** A corrupted unique with a socket more than its class rolls (e.g. a corrupted 3-socket Briskwrap) counts as its base's price ×12, with its own box on the Uniques page. Guy 2026-12-17; follows WOKEPOET-1025/1026.
