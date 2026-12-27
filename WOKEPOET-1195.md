---
id: WOKEPOET-1195
title: >-
  Native toolbar and item keys: Alt + F copies, icons open their tool, card gets
  out of the way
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
    date: '2026-12-25T13:29:38.556Z'
    comment: Created ticket.
    id: a-2026-12-25t13-29-38-556z
  - type: comment
    user: Claude
    date: '2026-12-27T23:08:27.364Z'
    comment: >-
      Board check 28 Dec 2026, against the native app. Shipped since 2.0.0.
      Left: your word that Alt + F works in the game. Pressing D twice with Ctrl
      held has code against it now (ctrl_kept in crates/app/src/platform.rs);
      whether the 20 ms case is gone isn't written down.
    selfAttested: true
    id: c-2026-12-27t23-08-27-364z
  - type: comment
    user: Agent
    date: '2026-12-27T23:10:00.437Z'
    comment: >-
      Guy, 28 Dec 2026: Alt + F works in the game. The old report of a plain D
      when it is pressed twice within 20 ms was not tested on its own; open a
      new ticket if it shows again.
    completionComment: true
    id: c-2026-12-27t23-10-00-437z
  - type: status_change
    from: Backlog
    to: Done
    user: Agent
    date: '2026-12-27T23:10:00.439Z'
needsAction: null
---
> Filed by Claude through the connector. The user did not write this text.

Part of WOKEPOET-1150, follows WOKEPOET-1154 and 1155. Built, not yet tested on Windows.

- Alt + F and the other Alt item keys copy the item (27c211ed0)
- An icon without a settings entry opens its tool, such as Net worth or Trades (d74070f74)
- The icon's card closes when its tool opens (93e324b72)
- Still open: Ctrl held and D pressed twice within 20 ms once gave the game a plain D

Done when Guy has seen Alt + F work in the game and both games pass on Windows.
