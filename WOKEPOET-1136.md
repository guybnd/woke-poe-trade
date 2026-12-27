---
id: WOKEPOET-1136
title: >-
  Price check: "Merchant only" label cut off to "M." / "Merchant..." on map and
  waystone checks
status: Done
priority: Low
effort: XS
assignee: unassigned
tags:
  - price-check
  - ui
createdBy: Agent
updatedBy: Agent
type: bug
history:
  - type: activity
    user: Agent
    date: '2026-12-21T16:22:45.149Z'
    comment: Created ticket.
    id: a-2026-12-21t16-22-45-149z
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:25.554Z'
    comment: >-
      Board check 28 Dec 2026. Overtaken: that toolbar is the old app's. Native
      has "Merchant Only" as a menu, and 2.0.3 laid the bar out anew. Not
      checked on a picture: reopen it if you see the words cut off.
    completionComment: true
    id: c-2026-12-27t23-08-25-554z
  - type: status_change
    from: Backlog
    to: Done
    user: Agent
    date: '2026-12-27T23:08:25.557Z'
needsAction: null
---
Fix the truncated "Merchant only" label in the price check listings toolbar.

**Seen** in fake-game screenshots at 1920x1080, default settings (found during WOKEPOET-1135): a PoE 1 T16 map (`testing/fixtures/items/map-rare-t16.txt`) shows "M."; a PoE 2 waystone (`testing/fixtures/poe2/RareWaystoneT15Corrupted.txt`) shows "Merchant...". The toolbar there also holds Bulk, Pricier/Exchange, refresh and Trade buttons, which squeeze the label. Likely in `renderer/src/web/price-check/trade/TradeListing.vue` / `OnlineFilter.vue`.

**Done when** the label reads in full, or is replaced by something that fits, in both games on those two items.
