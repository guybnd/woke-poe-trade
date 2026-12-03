---
id: WOKEPOET-935
title: 'Price check: empty strip under the verdict while the table waits'
status: In Progress
priority: Medium
effort: XS
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-03T12:43:31.853Z'
    comment: Created ticket.
---
Guy (summary page comment, Dec 3): "ugly empty forehead" above the price check header. Real: the band bar + listing funnel room sat empty ~0.5-0.9 s after the price showed, until the table's artificial wait ended. Fix: PriceVerdict draws the funnel as soon as the verdict has a range. PR https://github.com/guybnd/woke-poe-trade/pull/1434
