---
id: WOKEPOET-1179
title: 'Native design 1: one owner of the settings, changed by small patches'
status: Backlog
priority: None
effort: L
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Claude (connector)
type: chore
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-24T15:05:24.919Z'
    comment: Created ticket.
---
> Filed by Claude through the connector. The user did not write this text.

Part of epic WOKEPOET-1150. Best value of the design tickets: it removes a whole kind of lost setting.

**Now:** the overlay, the setup window, the tools and the web pages each hold a copy of the whole settings and save it whole. Two changes close together can undo one another, and a page that loaded earlier writes old values back.

**Wanted:** one store owns the settings. Everyone else reads a snapshot with a version and sends a patch ("this key is now that"). The store applies patches in order, saves once, and tells everyone. Whole-text saves from today's pages are turned into a patch against the version they were read at. The app's small preferences file gets one owner in the same way.

**Where:** `crates/setup/src/store.rs`, `crates/settings`, `crates/app/src/host.rs`, `overlay.rs`, `crates/pages`.

**Done when:** a test changes different settings from a page, the overlay and the setup window at once and all of them survive, in both games' profiles.
