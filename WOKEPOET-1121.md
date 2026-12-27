---
id: WOKEPOET-1121
title: >-
  price-check.spec.ts:218 resize is flaky (failed 1 of 4 on polish-levelling, 0
  of 4 on master)
status: Done
priority: None
effort: None
assignee: unassigned
tags:
  - tests
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-20T01:47:40.842Z'
    comment: Created ticket.
    id: a-2026-12-20t01-47-40-842z
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:25.507Z'
    comment: >-
      Board check 28 Dec 2026. Won't do: this is a test of the old app's price
      check window, which is no longer worked on. Native has its own tests for
      moving and sizing it.
    completionComment: true
    id: c-2026-12-27t23-08-25-507z
  - type: status_change
    from: Todo
    to: Done
    user: Agent
    date: '2026-12-27T23:08:25.508Z'
needsAction: null
---
> **TL;DR:** The price check window's drag-and-resize test failed once and then passed again with no relevant change. Find out what makes the corner drag miss the resize grip.

## What happened
- **The failure:** `testing/e2e/price-check.spec.ts:218` ("the window can be dragged, resized, saved and put back") failed in Tests run 50563270606 (polish-levelling at 9c76adc80, job 156018538882).
  - First attempt: the width didn't change (missed by 60, needs under 10). The CI screenshot shows the corner drag selecting the window's text instead of resizing it.
  - Retry: the width was right, but the height missed by 48.8 px (needs under 10).
- **polish-levelling passes:** b43736df0 (run 50522020853), 051a3d3ec (run 50561630254) and 824b93a26 (run 50564628368).
- **master passes:** 4 bisect runs at 2b04b7fbf (50565052547, 50565074160, 50565106676, 50565132111).

## Why #1743 is unlikely to be the cause
- The branch's only price window change is the hideout travel door in `TradeListing.vue` and `price-table.css`.
- The test checks a Divine Orb. `CheckedItem.vue` renders `<trade-listing>` only when `!exchangeView`, so on this test's exchange view the door never mounts.
- The door's CSS adds no `user-select`, padding or fixed element. Its "!" mark is absolute, inside the button, with `pointer-events: none`.

## Leads
- The window's content grows while the grip's box is measured: offers or a late card arriving after `Chaos 5` shows.
- Something laid over the bottom-right corner for a moment: a tip card or a toast.
- To check: run the spec in a loop (`--repeat-each 20`) on master.
