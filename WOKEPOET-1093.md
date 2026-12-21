---
id: WOKEPOET-1093
title: >-
  Loot filter editor polish: quiet rows, Strictness notches, one search, pile
  fit, rail exceptions, icon heads
status: Released
priority: Medium
effort: L
assignee: unassigned
tags:
  - loot-filter
  - ui
createdBy: Agent
updatedBy: You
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
  - type: activity
    user: Agent
    date: '2026-12-19T14:51:19.125Z'
    comment: Updated implementation link.
    id: a-2026-12-19t14-51-19-125z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1727, squash-merged as 1c153807d. Guy's six A picks are
      built for PoE 1 and PoE 2; the ruler is left as it is.

      - One spot per row steps price decides → hidden → always shown.

      - Strictness is seven named notches.

      - One search field.

      - Drops preview labels fit their column, with shown and hidden counted
      apart.

      - The rail shows only "Off", and tab counts are badges.

      - Column heads are icons.

      Proof: loot-filter-polish.spec.ts passes 2/2 (one test per game), and 163
      fake-game e2e and 2673 unit tests pass.
    date: '2026-12-19T14:51:23.801Z'
    completionComment: true
    id: c-2026-12-19t14-51-23-801z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-19T14:51:23.801Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T14:51:25.570Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.444Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1727'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Build Guy's six A picks from the Loot filter polish page (PoE 1 + PoE 2): quieter item rows with one state spot, a 7-notch Strictness ladder, one search field, Drops preview labels that fit, a rail and tabs that show only exceptions, and icon column heads. The ruler suggestion stays as it is.

Pick page: https://claude.ai/artifact/NSnGj5SFQwEyreZygQSVp1

- **rows A**: no orange tick on shown rows. One spot at the row's start cycles price decides -> hidden -> Always on (pin) -> price decides. "est." gets its own column so price digits align. Sticky row head is opaque.
- **strict A**: Strictness = 7 named notches (Soft..Uber+); during League start the levels above the cap dim with a lock.
- **search A**: on the Loot tab the toolbar search also filters the open page; the page's own "Find an item" field goes; other pages' matches show as a link.
- **pile A**: Drops preview labels wider than the column scale down to fit; the chip becomes two (shown / hidden).
- **counts A**: rail drops the repeated "On"; only exceptions show. Tab counts are a gold badge, only above 0.
- **heads A**: section column heads are icons with the words on hover (no uppercase eyebrows).
