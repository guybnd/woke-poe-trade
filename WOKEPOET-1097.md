---
id: WOKEPOET-1097
title: >-
  Settings polish: grouped search, row ticks + Undo, clash chips, sidebar
  switches, changed marks, league chips, one update check
status: Released
priority: Medium
effort: L
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-19T14:18:01.546Z'
    comment: Created ticket.
    id: a-2026-12-19t14-18-01-546z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-19T14:18:03.554Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-19t14-18-03-554z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-19T14:18:03.554Z'
  - type: activity
    user: Agent
    date: '2026-12-19T14:44:59.150Z'
    comment: Updated implementation link.
    id: a-2026-12-19t14-44-59-150z
  - type: activity
    user: Event Horizon
    date: '2026-12-19T15:15:38.598Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-19t15-15-38-598z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-19T15:15:38.613Z'
  - type: comment
    user: Agent
    comment: >-
      Merged PR #1732: all seven Settings polish picks (A). Grouped search with
      values and arrow keys; a tick plus title-bar Undo, which also shows in the
      game look; hotkey clash chips; sidebar On/Off; changed-from-default marks;
      league chips with "+ Private"; updates on Install & updates. Tested in PoE
      1 and PoE 2 (settings-polish.spec.ts ×2 games, unit tests).
    date: '2026-12-19T16:27:14.930Z'
    completionComment: true
    id: c-2026-12-19t16-27-14-930z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-19T16:27:14.930Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T16:27:16.436Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.373Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1732'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** Build Guy's seven Settings polish picks (all A) in one PR, PoE 1 and PoE 2.

Picks page: https://claude.ai/artifact/15JMczERVxXNJ2PbFheMKd (all A, no comments).

1. Search: results grouped by page with page icon, matched letters lit, current value, arrow keys + Enter.
2. Save: tick beside the changed control, Undo in the title bar for the visit (Ctrl Z), no bottom note.
3. Hotkey clashes: red key cell + "also X ↗" chip that jumps to the other row; no banner sentence.
4. Sidebar: pressed On/Off button per module row.
5. Changed marks: gold mark on changed rows, default + Reset in hover.
6. League: one chip row with + Private, same in setup; language warning one line.
7. Updates: check only in Install & updates; About links there.
