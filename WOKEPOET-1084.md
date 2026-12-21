---
id: WOKEPOET-1084
title: 'Loot filter (PoE 2): louder tablet drops'
status: Released
priority: None
effort: M
assignee: unassigned
tags:
  - loot-filter
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-19T09:32:52.877Z'
    comment: Created ticket.
    id: a-2026-12-19t09-32-52-877z
  - type: status_change
    from: Require Input
    to: In Progress
    user: Agent
    date: '2026-12-19T09:42:20.107Z'
  - type: activity
    user: Agent
    date: '2026-12-19T09:51:08.752Z'
    comment: >-
      Picks 1A/2A/3B built in PR 1721
      (https://github.com/guybnd/woke-poe-trade/pull/1721); CI running.
    id: a-2026-12-19t09-51-08-752z
  - type: activity
    user: Agent
    date: '2026-12-19T09:57:04.936Z'
    comment: Updated implementation link.
    id: a-2026-12-19t09-57-04-936z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1721: PoE 2 Precursor tablets drop at size 40+ with a medium
      Kite map icon and game sound 5, each base in its mechanic's colour;
      Decent/Big keep their step in the mechanic colour; Tink and unique tablets
      unchanged. Test loot-tablet-drops (4) fails 2/4 on master, passes on
      branch; all CI green. Not seen in the real game.
    date: '2026-12-19T09:57:12.408Z'
    completionComment: true
    id: c-2026-12-19t09-57-12-408z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-19T09:57:12.408Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T09:57:12.815Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.547Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1721'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Cheap Precursor tablets drop on Small (size 32, silent, no map icon, one purple). Guy wants them louder: bigger label, map icon, colour per mechanic, sound. Pick page up; build once picked.

Guy 2026-12-19: "tablet drops should be louder, with a map icon, a bit bigger label and nice coloring per mechanic maybe, and sound".

Pick page: https://claude.ai/artifact/JXoM2HRoT2DtDeBcNpujZf (how loud, colour per mechanic, which sound).

Code: tablets2 section (fragment-classes.ts FRAGMENT_LOOK, Always show), currencyLook in currency-weights.ts.
