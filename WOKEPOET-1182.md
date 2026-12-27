---
id: WOKEPOET-1182
title: 'Native design 4: saving the loot filter as clear states'
status: Backlog
priority: None
effort: M
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Claude
type: chore
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-24T15:05:27.762Z'
    comment: Created ticket.
    id: a-2026-12-24t15-05-27-762z
  - type: comment
    user: Claude
    date: '2026-12-27T23:08:27.266Z'
    comment: >-
      Board check 28 Dec 2026, against the native app. Still open: the flags are
      still in crates/filter-ui/src/model.rs.
    selfAttested: true
    id: c-2026-12-27t23-08-27-266z
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150.

**Now:** whether a filter is about to be written, and for whom, is spread over eight flags in `crates/filter-ui/src/model.rs` and `follow.rs` (`saving, switching, save_next, once_saved, building, picked` and the pending switch). Several faults of the 24 Dec review were two of these meeting. A second writer, `keep_written`, rewrites the file when no window has the filter open.

**Wanted:** one value that says what is on its way: nothing, prices, your save, a switch, a copy, each with its profile. One writer for both the open window and the background.

**Done when:** the flags are gone, the tests in `crates/filter-ui/tests/follow.rs` pass unchanged for both games, and new ones cover an edit, a profile switch and new prices arriving in every order.
