---
id: WOKEPOET-932
title: 'Price check: hide the chip''s small line while the big price chart is open'
status: Released
priority: Low
effort: XS
assignee: unassigned
tags:
  - price-check
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-03T12:31:37.088Z'
    comment: Created ticket.
    id: a-2026-12-03t12-31-37-088z
  - type: activity
    user: Agent
    date: '2026-12-03T12:31:39.861Z'
    comment: Updated implementation link.
    id: a-2026-12-03t12-31-39-861z
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1429. In the price check, the poe.ninja chip's small line now
      hides while the big price chart is open, and stays until the lazy chart
      has mounted. The chip keeps its price and %. Tested with PoE 1
      (Headhunter) and PoE 2 (Mageblood) fake-game specs; both fail on master.
      Adversarial review came back clear, and CI is green.
    date: '2026-12-03T12:43:44.662Z'
    completionComment: true
    id: c-2026-12-03t12-43-44-662z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-03T12:43:44.662Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T12:43:46.250Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.135Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1429'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Guy (artifact comment, Dec 3): "why have the same graph twice in small and big". The poe.ninja chip's sparkline is the big chart's 7-day series. PR https://github.com/guybnd/woke-poe-trade/pull/1429 hides it while the chart is open and keeps the number and %.
