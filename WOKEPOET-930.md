---
id: WOKEPOET-930
title: >-
  Market map: item art on tiles, word-safe names, "N more" category tiles,
  grouped thousands
status: Released
priority: Medium
effort: S
assignee: unassigned
tags:
  - market
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-03T12:21:12.603Z'
    comment: Created ticket.
    id: a-2026-12-03t12-21-12-603z
  - type: activity
    user: Agent
    date: '2026-12-03T12:21:15.161Z'
    comment: Updated implementation link.
    id: a-2026-12-03t12-21-15-161z
  - type: activity
    user: Agent
    date: '2026-12-03T13:22:32.306Z'
    comment: Updated implementation link.
    id: a-2026-12-03t13-22-32-306z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1427 (squash e2801c5703):

      - Market Map tiles show item art where there's room.

      - Names break only between words; a word too wide for its tile is cut with
      "…" in code.

      - Category tiles read "N more <Category>".

      - Big prices group thousands ("Listed 498,837").

      Checked in PoE 1 and PoE 2 by market-map.spec.ts. Startup JS is 6 bytes
      under master.
    date: '2026-12-03T13:22:34.067Z'
    completionComment: true
    id: c-2026-12-03t13-22-34-067z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-03T13:22:34.067Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T13:22:35.787Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.086Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1427'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Guy asked on the Dec 3 summary page whether Market map tiles have item icons and tooltips. He also picked Fix on three Looks-off items: names breaking mid-word, a PoE 2 tile named just "Currency", and "Listed 498837" with no thousands separator. PR https://github.com/guybnd/woke-poe-trade/pull/1427
