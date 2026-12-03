---
id: WOKEPOET-911
title: 'Flips: divine-vs-chaos sell gap column'
status: Done
priority: Medium
effort: S
assignee: unassigned
tags:
  - flips
  - divinetoll
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-03T02:27:41.046Z'
    comment: Created ticket.
    id: a-2026-12-03t02-27-41-046z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-03T02:33:02.368Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-03t02-33-02-368z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-03T02:33:02.368Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-03T03:03:30.071Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-03t03-03-30-071z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-03T03:03:30.077Z'
  - type: activity
    user: Agent
    date: '2026-12-03T04:13:23.791Z'
    comment: Updated implementation link.
    id: a-2026-12-03t04-13-23-791z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1412. Flips has a Sell for tab: the gap between selling each
      currency for divines or for chaos (exalts in PoE 2). Gaps over 30%, and
      cheap-currency gaps over 10%, read "check in game". League days 1-3 are
      left out. It reads poe.ninja only while Flips is on screen, and backs off
      on 429/5xx. PoE 1-only keys and settings are hidden in PoE 2. Tests:
      flips-sell-gap (16), flips-sell-read (6), flips-poe2-keys (2),
      flips-sell-for.spec (4, both games).
    date: '2026-12-03T04:13:29.648Z'
    completionComment: true
    id: c-2026-12-03t04-13-29-648z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-03T04:13:29.648Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T04:13:34.189Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1412'
reviewState: null
---
Adopt (round 2). Column in Flips showing the gap between selling for divines vs chaos (which side pays more after conversion). Both games. Build waits for the coordinator to relay Guy's mock pick.

Mock page: https://claude.ai/artifact/RcU9fjpwwjYSJGjH457Q95
