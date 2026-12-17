---
id: WOKEPOET-1050
title: >-
  Alt + C crafter, Alt + V scans; Runeshape scan renamed Expedition Solver; Set
  scan area
status: Released
priority: None
effort: M
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-17T10:02:41.858Z'
    comment: Created ticket.
    id: a-2026-12-17t10-02-41-858z
  - type: activity
    user: Agent
    date: '2026-12-17T13:49:21.019Z'
    comment: Updated implementation link.
    id: a-2026-12-17t13-49-21-019z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1673 (5b41a1d24): Alt + C opens Craft; Alt + Q reads the
      screen once in PoE 2 (rune chart or island tooltip/panel; any click
      dismisses; no dock icon); Expedition mode has no default key;
      key-to-result about 160-190 ms warm; island panel reads; prices for panels
      with no gilded rune; Combinations table loads as a data file (JS budget).
      On Guy's dev build.
    date: '2026-12-17T13:49:24.579Z'
    completionComment: true
    id: c-2026-12-17t13-49-24-579z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-17T13:49:24.580Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-17T13:49:26.163Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:43:55.937Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1673'
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** Alt + C opens our Craft (it takes the key from Craft of Exile). Alt + V is the screen-scan key: Essence scan in PoE 1, Expedition Solver in PoE 2. Runeshape scan is now called Expedition Solver. A new Set scan area box lets you drag where it reads the Combinations panel, as RuneTracker did.

Guy, 2026-12-17: "alt U is terrible shape to click. lets change to alt C to instead of craft of exile do our internal crafter. and do alt v for any such contextual" / "in runeshape we used to be able to set where the window looks for the glyphs" / "lets rename this tool to Expedition Solver".

- Keys: old defaults move once (Craft Alt + V → Alt + C, Essence Alt + E → Alt + V, Runeshape Alt + U → Alt + V). Keys you set yourself stay, and so does any key another tool already uses. Craft of Exile loses Alt + C if it had it.
- Rename: every name a user sees (module, dock, panel, Settings page, hotkey labels, search). An old default window title is renamed too. Internal ids stay.
- Set scan area: a button on the panel and in the dock menu. It shows a box at the built-in place; drag or resize it and Save, or pick Automatic. Saved as fractions of the window and passed to main for each frame.

Branch: hotkeys-alt-cv
