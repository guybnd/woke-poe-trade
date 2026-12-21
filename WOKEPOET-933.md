---
id: WOKEPOET-933
title: 'Price check: top of the card says each fact once'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - price-check
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-03T12:34:32.485Z'
    comment: Created ticket.
    id: a-2026-12-03t12-34-32-485z
  - type: activity
    user: Agent
    date: '2026-12-03T13:18:22.397Z'
    comment: Updated implementation link.
    id: a-2026-12-03t13-18-22-397z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1437 (merged 8ca6e3d7e5): one-row price check top card
      (price, listings band, poe.ninja chip), chart opens by league age with new
      24h/3 days views, no legend, chip sparkline hides while open; Foulborn
      list folds to 3 + "N more"; website shots retaken. Delivered page:
      https://claude.ai/artifact/8rLbnkS4BT1B8wuPtBoZrq
    date: '2026-12-03T14:04:37.298Z'
    completionComment: true
    id: c-2026-12-03t14-04-37-298z
  - type: status_change
    from: Require Input
    to: Ready
    user: Agent
    date: '2026-12-03T14:04:37.298Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T14:04:39.376Z'
  - type: activity
    user: Agent
    date: '2026-12-03T14:56:33.916Z'
    comment: >-
      Guy's Delivered picks: Fix Last league gap, Leave wrap + 24h. The gap was
      the website league shot's test data (stock chaos listings beside a 50 div
      poe.ninja price), not the app. Fixed in PR 1439 (merged): own Headhunter
      listings + band guard, shot retaken.
    id: a-2026-12-03t14-56-33-916z
  - type: activity
    user: Agent
    date: '2026-12-04T05:10:53.154Z'
    comment: >-
      Guy: top row too busy. Pick page (A range text / B band only / C answer
      only): https://claude.ai/artifact/AHGgSgdEgKeDiSLnC6qgXw
    id: a-2026-12-04t05-10-53-154z
  - type: activity
    user: Agent
    date: '2026-12-04T06:05:51.537Z'
    comment: >-
      Follow-up merged: https://github.com/guybnd/woke-poe-trade/pull/1442. The
      top row is now price, then a mini histogram (Guy's picks B + G), then the
      poe.ninja chip. The badge, "!", "N used" and the key moved into the hover.
      The same PR fixes patch-label-placement.spec, which failed by date.
    id: a-2026-12-04t06-05-51-537z
  - type: activity
    user: Agent
    date: '2026-12-04T08:01:59.359Z'
    comment: >-
      Guy still dislikes the top row, so I made a pick page with options A-D for
      what replaces it: https://claude.ai/artifact/3xPDySmzMso3EdYtHXLWB7
    id: a-2026-12-04t08-01-59-359z
  - type: activity
    user: Agent
    date: '2026-12-04T08:15:30.554Z'
    comment: >-
      Guy: drop the price row and every price guess, and redesign the whole top.
      The new pick page has layouts A/B/C and a poe.ninja mark question N1/N2:
      https://claude.ai/artifact/7p4ex7rhbJCt1UrLPkkT6i. It replaces the earlier
      pick page 3xPDySmzMso3EdYtHXLWB7.
    id: a-2026-12-04t08-15-30-554z
  - type: activity
    user: Agent
    date: '2026-12-06T05:01:33.672Z'
    comment: Updated implementation link.
    id: a-2026-12-06t05-01-33-672z
  - type: comment
    user: Agent
    comment: >-
      Shipped PR 1445: price row and prediction gone; header is three lines
      (name + poe.ninja mark, chips + tiles, facts); poe.ninja icon-only with
      price/change in hover, click opens chart under the name; listing warnings
      under the table. Tested PoE 1 + PoE 2 (price-check-top-lines spec, 10
      tests).
    date: '2026-12-06T05:01:39.720Z'
    completionComment: true
    id: c-2026-12-06t05-01-39-720z
  - type: status_change
    from: Done
    to: Ready
    user: Agent
    date: '2026-12-06T05:01:39.720Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-06T05:01:42.781Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.002Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1445'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** The price check card's top repeats itself (poe.ninja named 6 times, range/ninja price/7-day change twice each). Guy picks a cleaner layout (A/B/C) on the pick page, then build it for PoE 1 + PoE 2.

Pick page: https://claude.ai/artifact/UK3ditNNoHFYPHyiKn4i3b

Also check: Last league view shows Sell fast 145 chaos vs Patient 13.5 div and Listings 150c–1.2 div "listings −98%" (likely unit mix-up).
