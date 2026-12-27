---
id: WOKEPOET-1179
title: 'Native design 1: one owner of the settings, changed by small patches'
status: Done
priority: None
effort: L
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Agent
type: chore
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-24T15:05:24.919Z'
    comment: Created ticket.
    id: a-2026-12-24t15-05-24-919z
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:26.258Z'
    comment: >-
      Board check 28 Dec 2026. Changes made in two places at once are merged
      instead of written over each other (crates/settings/src/merge.rs), with a
      test that all of them survive (crates/setup/tests/all/copies.rs).
    completionComment: true
    id: c-2026-12-27t23-08-26-258z
  - type: status_change
    from: Backlog
    to: Done
    user: Agent
    date: '2026-12-27T23:08:26.259Z'
needsAction: null
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150. Best value of the design tickets: it removes a whole kind of lost setting.

**Now:** the overlay, the setup window, the tools and the web pages each hold a copy of the whole settings and save it whole. Two changes close together can undo one another, and a page that loaded earlier writes old values back.

**Wanted:** one store owns the settings. Everyone else reads a snapshot with a version and sends a patch ("this key is now that"). The store applies patches in order, saves once, and tells everyone. Whole-text saves from today's pages are turned into a patch against the version they were read at. The app's small preferences file gets one owner in the same way.

**Where:** `crates/setup/src/store.rs`, `crates/settings`, `crates/app/src/host.rs`, `overlay.rs`, `crates/pages`.

**Done when:** a test changes different settings from a page, the overlay and the setup window at once and all of them survive, in both games' profiles.
