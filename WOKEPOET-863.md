---
id: WOKEPOET-863
title: PoE 2 bug hunt across every PoE 2 tool
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T13:43:58.070Z'
    comment: Created ticket.
    id: a-2026-12-01t13-43-58-070z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-01T13:44:01.968Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-01t13-44-01-968z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-01T13:44:01.968Z'
  - type: activity
    user: Agent
    date: '2026-12-01T13:45:46.090Z'
    comment: >-
      Worktree wt\poe2-bug-hunt (branch poe2-bug-hunt). 5 area hunters running:
      price check, loot filter, Client.txt tools, map mods/logbooks,
      PoB/trades/settings/Claude link.
    id: a-2026-12-01t13-45-46-090z
  - type: activity
    user: Agent
    date: '2026-12-01T14:10:47.656Z'
    comment: >-
      Hunt done (5 areas). Pick page for 9 design calls:
      https://claude.ai/artifact/CF1Uiw6MjRQvg8R43JYhWM . Bug list:
      E:\Git\woke\scratch\poe2-bug-hunt\bug-list.md. Fixers on price check, loot
      filter, map mods running.
    id: a-2026-12-01t14-10-47-656z
  - type: activity
    user: Event Horizon
    date: '2026-12-01T14:16:17.814Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-01t14-16-17-814z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-01T14:16:18.491Z'
  - type: activity
    user: Agent
    date: '2026-12-01T15:36:14.609Z'
    comment: Updated implementation link.
    id: a-2026-12-01t15-36-14-609z
  - type: comment
    user: Agent
    comment: >-
      PR 1360 merged: 27 PoE 2 sure bugs fixed (price check, loot filter, map
      mods, Client.txt tools, PoB, Settings, Claude link) plus 8 recommended
      picks built. Picks page https://claude.ai/artifact/CF1Uiw6MjRQvg8R43JYhWM
      pending Guy; unverified list in
      E:\Git\woke\scratch\poe2-bug-hunt\bug-list.md.
    date: '2026-12-01T15:36:16.714Z'
    completionComment: true
    id: c-2026-12-01t15-36-16-714z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-01T15:36:16.714Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T15:36:17.192Z'
  - type: activity
    user: Agent
    date: '2026-12-02T01:29:39.011Z'
    comment: >-
      Picks read: all A except pob-level B. B built and merged in
      https://github.com/guybnd/woke-poe-trade/pull/1378 (PoB builds follows
      level in PoE 2 via logged quest points).
    id: a-2026-12-02t01-29-39-011z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.684Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1360'
reviewState: null
subtasks:
  - WOKEPOET-869
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Overnight bug hunt (woke-bug-hunt, PoE 2 mode): price check, loot filter, run timer/Timeline, Map mods + Planner, PoB/Character, Trades, Session story/analytics, Death recap, Boss runs, Drop counter, Logbooks, Settings/setup, Claude link. Skip Ctrl+Space. Real PoE 2 Client.txt + fixtures. Sure bugs in one batch PR with PoE 1 regression checks; design calls on a pick page.
