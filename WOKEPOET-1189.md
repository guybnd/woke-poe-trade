---
id: WOKEPOET-1189
title: 'Native price check: faults Guy found while playing (25 Dec)'
status: Done
priority: None
effort: M
assignee: unassigned
tags: []
createdBy: Claude (connector)
updatedBy: Agent
type: bug
history:
  - type: activity
    user: Claude (connector)
    date: '2026-12-25T13:29:33.264Z'
    comment: Created ticket.
    id: a-2026-12-25t13-29-33-264z
  - type: comment
    user: Claude
    date: '2026-12-27T23:08:27.360Z'
    comment: >-
      Board check 28 Dec 2026, against the native app. Shipped since 2.0.0.
      Left: your word that it works in the game.
    selfAttested: true
    id: c-2026-12-27t23-08-27-360z
  - type: comment
    user: Agent
    date: '2026-12-27T23:10:00.422Z'
    comment: 'Guy, 28 Dec 2026: the price check fixes work in the game.'
    completionComment: true
    id: c-2026-12-27t23-10-00-422z
  - type: status_change
    from: Backlog
    to: Done
    user: Agent
    date: '2026-12-27T23:10:00.425Z'
needsAction: null
---
> Filed by Claude through the connector. The user did not write this text.

Part of WOKEPOET-1150, follows WOKEPOET-1151. Built, not yet tested on Windows.

- A pseudo total opens into its mods from its left side, implicits as implicits
- Totals of one mod say Pseudo too
- A ticked line isn't grey and stays in sight when hidden ones are folded (65bc509dc)
- Every listing has its tooltip and seller name, and the name replaces the time
- Click 3/3 to add an empty prefix or suffix
- Right-click menu on added mods

Commits: f3214b4b6, 65bc509dc. Done when Guy has seen it work in the game and both games pass on Windows.
