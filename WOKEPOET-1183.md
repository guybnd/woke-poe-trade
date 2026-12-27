---
id: WOKEPOET-1183
title: 'Native design 5: split overlay.rs and the price check panel into parts'
status: Backlog
priority: None
effort: L
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Claude
type: chore
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-24T15:05:28.762Z'
    comment: Created ticket.
    id: a-2026-12-24t15-05-28-762z
  - type: comment
    user: Claude
    date: '2026-12-27T23:08:27.270Z'
    comment: >-
      Board check 28 Dec 2026, against the native app. Half done: overlay.rs is
      split into a file per subject (27 Dec) and is about 640 lines now. The
      price check's Panel still has its long list of fields.
    selfAttested: true
    id: c-2026-12-27t23-08-27-270z
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150.

**Now:** `crates/app/src/overlay.rs` is about 1,900 lines around one very large struct, and the price check's `Panel` has about 60 fields that are reset by hand when an item is checked again. A field forgotten there shows the last item's data.

**Wanted:** the overlay keeps only which windows are up; each feature under `src/overlay/` owns its own state. In the panel, everything that belongs to one item lives in one value that is replaced whole. Menus, notes with timers and title bars become shared parts in `crates/ui`.

**Done when:** no reset list is left, each feature can be tested without the whole overlay, and price check speed is unchanged.
