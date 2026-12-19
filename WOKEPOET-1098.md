---
id: WOKEPOET-1098
title: >-
  Map mods polish: reward columns, search card, load states, rewards pane, scan
  tiles, PoE 2 cues
status: Todo
priority: Medium
effort: L
assignee: unassigned
tags:
  - map-mods
  - ui
createdBy: Agent
updatedBy: Event Horizon
history:
  - type: activity
    user: Agent
    date: '2026-12-19T14:18:02.326Z'
    comment: Created ticket.
    id: a-2026-12-19t14-18-02-326z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-19T14:18:11.952Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-19t14-18-11-952z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-19T14:18:11.952Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-19T14:48:38.455Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-19t14-48-38-455z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-19T14:49:01.349Z'
needsAction: null
---
> **TL;DR:** Build Guy's six A picks from the Map mods polish page (2026-12-19). The Planner legend (idea 5) wasn't picked: leave it as it is.

Pick page: https://claude.ai/artifact/2qz7AKTtbBYusD9s9ZmS9h (source `E:\Git\woke\scratch\polish-map-mods\gen.mjs`)

1. **rows A:** the reward numbers on mod rows go into fixed right-aligned columns under game-art headers (Atlas drops, Orb of Alchemy, Herd scarab, More), brighter when bigger, with the search token as the last column. PoE 2 Waystones gets the same grid with its five reward icons.
2. **search A:** the Stash search becomes one card: the meter sits on the box, trimmed / too long show as chips (the biggest mods as clickable chips), Copy, Paste and Save share one row, and Trim is a scissors toggle. PoE 2 gets Save to the Regex library.
3. **states A:** placeholder rows while loading, and a Try again box after a failed read on Waystones, Tablets, Juice, Planner and Expedition and the PoE 1 Planner. PoE 1 Maps gets a "No reward numbers" chip with Try again.
4. **rewards A:** art on each stat, the every / any one switch in the heading, the hint moves into the (i), and PoE 2's skip state becomes a lock chip.
5. **scan A:** Scan and Roll as tiles with key caps, and a ghost tally at 0 (PoE 1 only).
6. **poe2 A:** rated counts on the PoE 2 tabs, the Map mods art in the header, and Trials rated with one chip that has a gold mark for your own rating.

Both games need fake-game specs.
