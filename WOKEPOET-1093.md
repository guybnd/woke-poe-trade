---
id: WOKEPOET-1093
title: >-
  Loot filter editor polish: quiet rows, Strictness notches, one search, pile
  fit, rail exceptions, icon heads
status: Todo
priority: Medium
effort: L
assignee: unassigned
tags:
  - loot-filter
  - ui
createdBy: Agent
updatedBy: Event Horizon
history:
  - type: activity
    user: Agent
    date: '2026-12-19T14:17:45.836Z'
    comment: Created ticket.
    id: a-2026-12-19t14-17-45-836z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-19T14:18:04.633Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-19t14-18-04-633z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-19T14:18:04.633Z'
  - type: activity
    user: Agent
    date: '2026-12-19T14:26:27.439Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1727 opened (branch
      loot-editor-polish, worktree E:\Git\woke\wt\loot-editor-polish). Waiting
      for CI.
    id: a-2026-12-19t14-26-27-439z
  - type: activity
    user: Event Horizon
    date: '2026-12-19T14:48:38.455Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-19t14-48-38-455z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-19T14:48:42.840Z'
needsAction: null
---
> **TL;DR:** Build Guy's six A picks from the Loot filter polish page (PoE 1 + PoE 2): quieter item rows with one state spot, a 7-notch Strictness ladder, one search field, Drops preview labels that fit, a rail and tabs that show only exceptions, and icon column heads. The ruler suggestion stays as it is.

Pick page: https://claude.ai/artifact/NSnGj5SFQwEyreZygQSVp1

- **rows A**: no orange tick on shown rows. One spot at the row's start cycles price decides -> hidden -> Always on (pin) -> price decides. "est." gets its own column so price digits align. Sticky row head is opaque.
- **strict A**: Strictness = 7 named notches (Soft..Uber+); during League start the levels above the cap dim with a lock.
- **search A**: on the Loot tab the toolbar search also filters the open page; the page's own "Find an item" field goes; other pages' matches show as a link.
- **pile A**: Drops preview labels wider than the column scale down to fit; the chip becomes two (shown / hidden).
- **counts A**: rail drops the repeated "On"; only exceptions show. Tab counts are a gold badge, only above 0.
- **heads A**: section column heads are icons with the words on hover (no uppercase eyebrows).
