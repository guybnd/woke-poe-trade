---
id: WOKEPOET-901
title: 'Price check: unique premiums line (6L/5L/corrupted/foil/foulborn multipliers)'
status: Released
priority: Medium
effort: M
assignee: unassigned
tags:
  - price-check
  - divinetoll
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-03T02:13:26.008Z'
    comment: Created ticket.
    id: a-2026-12-03t02-13-26-008z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-03T02:15:14.072Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-03t02-15-14-072z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-03T02:15:14.072Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-03T02:45:29.972Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-03t02-45-29-972z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-03T02:45:29.981Z'
  - type: activity
    user: Agent
    date: '2026-12-03T04:18:38.970Z'
    comment: Updated implementation link.
    id: a-2026-12-03t04-18-38-970z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1417. A unique's price check shows a chip for each version:
      PoE 1 has 6-link, 5-link, corrupted, foil and Foulborn; PoE 2 has
      corrupted and sockets. Each chip shows the real price, then a dim ×N.
      Clicking a chip reruns the check for that version (unticking the item's
      mods and property filters), and clicking it again restores the search.
      Reads are saved only from clean searches. Tests: unique-premiums (PoE 1
      13, PoE 2 6), unique-premiums.spec (3).
    date: '2026-12-03T04:18:43.545Z'
    completionComment: true
    id: c-2026-12-03t04-18-43-545z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-03T04:18:43.545Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T04:18:47.968Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.288Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1417'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
On a unique price check, one line showing what each property is worth as a multiplier vs the plain item: 6-link, 5-link, corrupted, foil, foulborn (PoE 1); PoE 2: corrupted and sockets only. Source: poe.ninja variants plus our own trade reads. Idea from divinetoll.com (rebuild only, no code/numbers copied).

Pick page: https://claude.ai/artifact/BsdC4veAHmsXuBwMgNu8yR (card 1, Adopt)
