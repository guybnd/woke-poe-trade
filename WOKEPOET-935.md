---
id: WOKEPOET-935
title: 'Price check: empty strip under the verdict while the table waits'
status: Released
priority: Medium
effort: XS
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-03T12:43:31.853Z'
    comment: Created ticket.
    id: a-2026-12-03t12-43-31-853z
  - type: activity
    user: Agent
    date: '2026-12-03T13:22:49.506Z'
    comment: Updated implementation link.
    id: a-2026-12-03t13-22-49-506z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1434 (squash 4e57ac6): the band bar and funnel now draw as
      soon as the price shows. The room stays at full height until loading ends.
      Spec funnel-room-filled.spec.ts runs in PoE 1 and PoE 2, including a
      two-page case. The startup JS budget was not raised (net −53 bytes).
    date: '2026-12-03T13:22:50.972Z'
    completionComment: true
    id: c-2026-12-03t13-22-50-972z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-03T13:22:50.972Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T13:22:53.884Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.086Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1434'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Guy (summary page comment, Dec 3): "ugly empty forehead" above the price check header. Real: the band bar + listing funnel room sat empty ~0.5-0.9 s after the price showed, until the table's artificial wait ended. Fix: PriceVerdict draws the funnel as soon as the verdict has a range. PR https://github.com/guybnd/woke-poe-trade/pull/1434
