---
id: WOKEPOET-1034
title: 'Craft: one mod list per side, with locks and group tabs'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - craft
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-16T13:36:16.436Z'
    comment: Created ticket.
    id: a-2026-12-16t13-36-16-436z
  - type: activity
    user: Agent
    date: '2026-12-16T13:36:17.996Z'
    comment: Updated implementation link.
    id: a-2026-12-16t13-36-17-996z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1632 (squash 4c4d4a2): each side is one mod list. The
      item's mods are green in place, a lock with its reason marks mods that
      can't roll, essence-only mods are purple rows with the essence's icon and
      tooltip, and group tabs light excluded mods red on hover. CI was green;
      the unit tests cover a PoE 1 body armour and a PoE 2 ring, and the
      fake-game specs run in both games.
    date: '2026-12-16T13:36:23.193Z'
    completionComment: true
    id: c-2026-12-16t13-36-23-193z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-16T13:36:23.193Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-16T13:36:24.734Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:05.549Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1632'
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** Each side of the Craft window is one mod list. The item's mods are green in place, a lock (with a reason on hover) marks mods that can't roll, essence-only mods are purple rows with the essence's tooltip, and a link tab lights the mods a mod excludes in red. Shipped in PR #1632.
