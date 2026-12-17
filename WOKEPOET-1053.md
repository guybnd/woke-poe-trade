---
id: WOKEPOET-1053
title: Roll bar right-click target + handles; right-click menus redesign
status: Released
priority: None
effort: M
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-17T11:12:12.581Z'
    comment: Created ticket.
    id: a-2026-12-17t11-12-12-581z
  - type: activity
    user: Agent
    date: '2026-12-17T11:12:14.548Z'
    comment: Updated implementation link.
    id: a-2026-12-17t11-12-14-548z
  - type: comment
    user: Agent
    comment: >-
      Shipped and merged. PR 1672: the roll bar strip (numbers, 2 px above, 6 px
      below) takes the right-click for the max; grab handles on both ends with
      the game's ↔ cursor through the drag. PR 1674: shared right-click menu
      redesign (icon squares, gold headings, value column, Auto/Always/Never
      switch). Both tested in PoE 1 and PoE 2 (fake-game specs), dev build on
      master 849e1f3e7. Open: not tried in the real game.
    date: '2026-12-17T11:12:16.493Z'
    completionComment: true
    id: c-2026-12-17t11-12-16-493z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-17T11:12:16.493Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-17T11:12:18.511Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:43:56.857Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1674'
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** The roll bar's right-click for the max now hits anywhere on its strip, with drag handles and a ↔ cursor (PR 1672). Every right-click menu got icons, gold headings, boxed numbers and an Auto/Always/Never switch (PR 1674).

Guy, 2026-12-17: hard to right-click the roll bar for the upper clamp; context menus look bad and hard to read.

Picks page: https://claude.ai/artifact/CMnEMh3noS41mn4eAxfqXk (look A, bounds A, on/off A, bar B).

- https://github.com/guybnd/woke-poe-trade/pull/1672
- https://github.com/guybnd/woke-poe-trade/pull/1674
