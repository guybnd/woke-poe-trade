---
id: WOKEPOET-846
title: 'Gear page: hovering rows lags'
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T05:08:16.035Z'
    comment: Created ticket.
    id: a-2026-12-01t05-08-16-035z
  - type: activity
    user: Agent
    date: '2026-12-01T05:15:16.334Z'
    comment: Updated implementation link.
    id: a-2026-12-01t05-15-16-334z
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1329: row hover swap by visibility + always-on filter, no
      multicol relayout on hover.
    date: '2026-12-01T05:15:16.709Z'
    completionComment: true
    id: c-2026-12-01t05-15-16-709z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T05:15:16.709Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T05:15:17.143Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.196Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1329'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Guy 2026-12-01: hovering the lines on the Gear page feels laggy.

Cause: ScoreRow's hover icon to tick box swap used display (and a brightness filter added on hover). Inside the packed CSS columns (PR 1318) any of those relayouts the whole multicol: ~16-24 ms each way per hover in the overlay. Visibility swap and an always-on filter: ~0.1 ms (synthetic multicol test in the live overlay over CDP). Branch gear-hover.
