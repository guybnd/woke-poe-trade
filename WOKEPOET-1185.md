---
id: WOKEPOET-1185
title: 'Native design 7: one poe.ninja reader and one currency conversion'
status: Backlog
priority: None
effort: M
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Claude (connector)
type: chore
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-24T15:05:30.104Z'
    comment: Created ticket.
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150.

**Now:** the price book, daily prices and a few background jobs each ask poe.ninja with their own pause and retry rules, and converting a listing into chaos is written several times (some knew divines only, which mattered most in PoE 2).

**Wanted:** one reader that joins equal requests, waits once for everybody after "too many requests", and keeps answers. One `Rates` conversion used by listings, unidentified prices, charts and sums.

**Done when:** two windows asking for the same thing cause one request, a pause holds for all of them, and there is a single function that turns an amount and a currency into chaos, tested with prices of both games.
