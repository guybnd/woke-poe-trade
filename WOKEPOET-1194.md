---
id: WOKEPOET-1194
title: 'Native Craft: fractured mods can be removed, a white item clears all mods'
status: Done
priority: None
effort: S
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Agent
type: bug
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-25T13:29:37.522Z'
    comment: Created ticket.
    id: a-2026-12-25t13-29-37-522z
  - type: comment
    user: Agent
    date: '2026-12-27T23:08:26.415Z'
    comment: >-
      Board check 28 Dec 2026. Shipped in 2.0.0: making an item white takes
      every mod off, a fractured one too (crates/craft/src/edits.rs).
    completionComment: true
    id: c-2026-12-27t23-08-26-415z
  - type: status_change
    from: Backlog
    to: Done
    user: Agent
    date: '2026-12-27T23:08:26.416Z'
needsAction: null
---
> Filed by Claude through the connector. The user did not write this text.

Part of WOKEPOET-1150, follows WOKEPOET-1176. In progress.

Right-click on a fractured mod did nothing, and the mod stayed when the item was made white. The same fix goes into today's app after its release.

Done when it works in both games on Windows.
