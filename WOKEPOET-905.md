---
id: WOKEPOET-905
title: 'Net worth: inflation basket split (divine fell vs chaos squeezed)'
status: Done
priority: Medium
effort: M
assignee: unassigned
tags:
  - net-worth
  - divinetoll
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-03T02:13:35.459Z'
    comment: Created ticket.
    id: a-2026-12-03t02-13-35-459z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-03T02:15:15.685Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-03t02-15-15-685z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-03T02:15:15.685Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-03T02:45:29.972Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-03t02-45-29-972z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-03T02:45:31.539Z'
  - type: activity
    user: Agent
    date: '2026-12-03T03:19:06.341Z'
    comment: Updated implementation link.
    id: a-2026-12-03t03-19-06-341z
  - type: comment
    user: Agent
    comment: >-
      Shipped PR 1408: Net worth Per hour shows Divine move vs a 12-currency
      basket priced in chaos and divines (which side moved), hovers on Today/Per
      hour. PoE 1 only, PoE 2 reads nothing (tested). Window = real gap up to
      ~24h (app keeps 3 days of snapshots; mock's 7d open).
    date: '2026-12-03T03:19:07.550Z'
    completionComment: true
    id: c-2026-12-03t03-19-07-550z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-03T03:19:07.551Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T03:19:11.717Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1408'
reviewState: null
---
Inflation line measures against divines only (PR 1323). Add a fixed basket of goods priced in both chaos and divines so Net worth and Flips can say whether the divine fell or chaos got squeezed. PoE 1 (Net worth is PoE 1 only).

Pick page: https://claude.ai/artifact/BsdC4veAHmsXuBwMgNu8yR (card 5, Adopt)
