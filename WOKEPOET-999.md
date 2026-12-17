---
id: WOKEPOET-999
title: >-
  Prices tab: divine past one divine, step-jump sort, Select menu and Catch up
  on the bar
status: Released
priority: Medium
effort: None
assignee: unassigned
tags:
  - loot-filter
  - ui
createdBy: Agent
updatedBy: Guy
parentId: WOKEPOET-996
history:
  - type: activity
    user: Agent
    date: '2026-12-15T02:21:39.100Z'
    comment: Created ticket.
    id: a-2026-12-15t02-21-39-100z
  - type: activity
    user: Agent
    date: '2026-12-15T02:21:39.100Z'
    comment: Created as subtask of WOKEPOET-996.
    id: a-2026-12-15t02-21-39-100z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-15T04:27:54.075Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-15t04-27-54-075z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-15T04:27:54.075Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-15T04:58:17.015Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-15t04-58-17-015z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-15T04:58:17.017Z'
  - type: activity
    user: Agent
    date: '2026-12-15T05:13:54.473Z'
    comment: Updated implementation link.
    id: a-2026-12-15t05-13-54-473z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1567 (merged). Prices read in div once worth a divine (live
      rate; PoE 2's in exalts), else ex / chaos. Needs a second look, Going up
      and Going down sort by steps jumped, then price. Bar: count, Select ▾
      (All, None, Going up, Going down, Needs a second look, with counts), Undo,
      Apply, Catch up: N as a button past 50 waiting; the card under the sticky
      bar is gone. Bulk Apply/Keep/Tomorrow on the right-click menu with 2+
      ticked. Proof: filter-price-review-polish.test.ts (3 new tests, both
      games), price-review.spec.ts PoE 1 + PoE 2. Mock vs build:
      https://claude.ai/artifact/DQxxTRM3HmvveCuoior46R. Not shown: Catch up
      button itself (fixtures have 4 moves).
    date: '2026-12-15T05:13:57.226Z'
    completionComment: true
    id: c-2026-12-15t05-13-57-226z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-15T05:13:57.227Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-15T05:13:58.984Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:25.402Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1567'
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
> **TL;DR:** Picks unit=A, group=A, head=A. Each price picks its unit with the live divine rate like the price check (both games); Going up/down sorted by step jump then price; top bar: count, Select menu (All, None, Going up, Going down, Needs a second look), Apply, Catch up button shown past 50 moves; bulk Tomorrow/Keep in the right-click menu.

Mocks: sections 4 A, 6 A, 7 A of https://claude.ai/artifact/KUeNEEvEYF9HkrPitsnSgt.
