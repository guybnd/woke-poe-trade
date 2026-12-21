---
id: WOKEPOET-1082
title: 'Craft (PoE 2): show alloys and their mods'
status: Released
priority: Medium
effort: S
assignee: unassigned
tags:
  - craft
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-19T09:09:22.717Z'
    comment: Created ticket.
    id: a-2026-12-19t09-09-22-717z
  - type: activity
    user: Agent
    date: '2026-12-19T09:17:05.337Z'
    comment: Updated implementation link.
    id: a-2026-12-19t09-17-05-337z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1718 (3da18f558): PoE 2's 13 alloys are in Craft. They
      appear as a row under the essence grid and as Alloy mod rows. A held alloy
      swaps a random mod on a Rare item. Ctrl+Space has a "<slot> alloy mods"
      chip. Open: the game's rules for alloys (whether the one-essence-mod limit
      and the Crystallisation omens apply to them).
    date: '2026-12-19T09:41:33.889Z'
    completionComment: true
    id: c-2026-12-19t09-41-33-889z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-19T09:41:33.890Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T09:41:35.508Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.548Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1718'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Craft left PoE 2's 13 alloys out (the mod table build kept only "Essence" rows from the game's essence table). Add them: a row under the essence grid, "Alloy" mod rows, held alloys swap a random mod on a Rare item.

Guy asked 2026-12-19 ("do we not show alloy mods?"), screenshot of Cyclonic Alloy's boots mod missing.

- Build: `alloy` list per kind beside `essence` (build-poe2-mod-tiers.mjs).
- Craft: pool reads it, grid row, Alloy chip, engine swap on Rare.
- Ctrl+Space: "<slot> alloy mods" chip.
