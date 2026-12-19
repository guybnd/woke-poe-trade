---
id: WOKEPOET-1084
title: 'Loot filter (PoE 2): louder tablet drops'
status: In Progress
priority: None
effort: M
assignee: unassigned
tags:
  - loot-filter
  - poe2
createdBy: Agent
updatedBy: Agent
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
needsAction: null
---
> **TL;DR:** Cheap Precursor tablets drop on Small (size 32, silent, no map icon, one purple). Guy wants them louder: bigger label, map icon, colour per mechanic, sound. Pick page up; build once picked.

Guy 2026-12-19: "tablet drops should be louder, with a map icon, a bit bigger label and nice coloring per mechanic maybe, and sound".

Pick page: https://claude.ai/artifact/JXoM2HRoT2DtDeBcNpujZf (how loud, colour per mechanic, which sound).

Code: tablets2 section (fragment-classes.ts FRAGMENT_LOOK, Always show), currencyLook in currency-weights.ts.
