---
id: WOKEPOET-1018
title: >-
  Price check: fractured mod switch, Change to pseudo, open-modifier row (PoE 1
  + PoE 2)
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - price-check
  - feature
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-16T03:37:11.677Z'
    comment: Created ticket.
    id: a-2026-12-16t03-37-11-677z
  - type: activity
    user: Agent
    date: '2026-12-16T03:37:13.497Z'
    comment: Updated implementation link.
    id: a-2026-12-16t03-37-13-497z
  - type: comment
    user: Agent
    comment: >-
      Merged as 963b70a (PR #1602). Shipped: an open-modifier row in both games,
      a "fractured" chip/tag that switches only the fracture, and right-click
      Change to pseudo on a lone fractured mod. Tests: 39 unit tests (PoE 1 +
      PoE 2) and new fake-game specs in both games; CI green. Startup JS is at
      its 1650 KB budget.
    date: '2026-12-16T03:37:15.344Z'
    completionComment: true
    id: c-2026-12-16t03-37-15-344z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-16T03:37:15.344Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-16T03:37:16.663Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:17.950Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1602'
needsAction: null
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
> **TL;DR:** A player asked for an empty-mods row in the default price check and for fractured res to count in pseudo totals. Shipped in PR #1602 with Guy's picks from 2026-12-16.

Player request (PoE 2, DizzySlammer): show an empty-mods field by default, and treat fractured mods like normal ones (fractured res was missing from the pseudo total).

Shipped:
- **Open-modifier row** shown, unticked, in both games. In PoE 2 it is the prefix/suffix/affix count from the item's mods; in PoE 1 it is the existing crafted/empty row, no longer hidden.
- **Fractured switch:** the Tooltip lines chip reads "fractured" and is struck through when off. In Rows, the fractured tag toggles it. Either way the row keeps its tick and roll.
- **Right-click "Change to pseudo"** on a lone fractured mod swaps it for its pseudo total. "Back to the fractured mod" undoes it.
