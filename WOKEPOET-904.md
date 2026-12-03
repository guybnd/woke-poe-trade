---
id: WOKEPOET-904
title: 'Ctrl+Space anoint: total oil cost + sort by cost'
status: Done
priority: Medium
effort: S
assignee: unassigned
tags:
  - ctrl-space
  - divinetoll
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-03T02:13:33.050Z'
    comment: Created ticket.
    id: a-2026-12-03t02-13-33-050z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-03T02:15:15.282Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-03t02-15-15-282z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-03T02:15:15.282Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-03T02:45:29.972Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-03t02-45-29-972z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-03T02:45:31.164Z'
  - type: activity
    user: Agent
    date: '2026-12-03T03:56:01.948Z'
    comment: Updated implementation link.
    id: a-2026-12-03t03-56-01-948z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1410. Ctrl+Space anoints show their oil cost, cheapest
      first, including keystones (Worship the Blightheart). You can search by
      oil name, a trailing "by" is ignored, the list says "A to Z" when nothing
      is priced, and oils run lowest tier first. PoE 2 covers instill emotions.
      Tests: search-anoint-list.test.ts (16), search-tree.test.ts (11).
    date: '2026-12-03T03:56:07.092Z'
    completionComment: true
    id: c-2026-12-03t03-56-07-092z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-03T03:56:07.092Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T03:56:10.045Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1410'
reviewState: null
---
Anoint lookup (search/lookups/tree.ts withOils) shows the 3 oils; add total oil cost from current prices and allow sorting by it. PoE 2 has its own recipes, same idea.

Pick page: https://claude.ai/artifact/BsdC4veAHmsXuBwMgNu8yR (card 4, Adopt)
