---
id: WOKEPOET-1050
title: >-
  Alt + C crafter, Alt + V scans; Runeshape scan renamed Expedition Solver; Set
  scan area
status: In Progress
priority: None
effort: M
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-17T10:02:41.858Z'
    comment: Created ticket.
---
> **TL;DR:** Alt + C opens our Craft (it takes the key from Craft of Exile). Alt + V is the screen-scan key: Essence scan in PoE 1, Expedition Solver in PoE 2. Runeshape scan is now called Expedition Solver. A new Set scan area box lets you drag where it reads the Combinations panel, as RuneTracker did.

Guy, 2026-12-17: "alt U is terrible shape to click. lets change to alt C to instead of craft of exile do our internal crafter. and do alt v for any such contextual" / "in runeshape we used to be able to set where the window looks for the glyphs" / "lets rename this tool to Expedition Solver".

- Keys: old defaults move once (Craft Alt + V → Alt + C, Essence Alt + E → Alt + V, Runeshape Alt + U → Alt + V). Keys you set yourself stay, and so does any key another tool already uses. Craft of Exile loses Alt + C if it had it.
- Rename: every name a user sees (module, dock, panel, Settings page, hotkey labels, search). An old default window title is renamed too. Internal ids stay.
- Set scan area: a button on the panel and in the dock menu. It shows a box at the built-in place; drag or resize it and Save, or pick Automatic. Saved as fractions of the window and passed to main for each frame.

Branch: hotkeys-alt-cv
