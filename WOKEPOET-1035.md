---
id: WOKEPOET-1035
title: >-
  Tooltips 1:1 with the game: art, icons, background, layout, colours (PoE 1 +
  PoE 2, all item kinds)
status: Released
priority: High
effort: L
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-16T14:21:37.500Z'
    comment: Created ticket.
    id: a-2026-12-16t14-21-37-500z
  - type: activity
    user: Agent
    date: '2026-12-16T16:08:36.586Z'
    comment: Updated implementation link.
    id: a-2026-12-16t16-08-36-586z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1641 (merged e0ee619d).

      - PoE 2 tooltips use the game's own header and separator art and the
      measured colours.

      - Gems draw as the game's skill tooltip: icon, kind, tags, "Level:" first,
      "Requires:" wording, italic description, no Cast Time on attacks.

      - Listed PoE 2 gems get a tooltip with a ring per support socket.

      - Items name their class first; listing rune lines show in pale blue;
      values raised by mods show in blue.

      - PoE 1 gets the game's gem header.

      - Left out because the data doesn't have them: Added Attack Time, the
      culture word, and the level breakdown.
    date: '2026-12-16T16:08:40.060Z'
    completionComment: true
    id: c-2026-12-16t16-08-40-060z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-16T16:08:40.060Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-16T16:08:41.486Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:03.355Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1641'
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** Make our tooltips look exactly like the game's: the game's own frame art, gem/item icons, background, layout and every colour (tabs included), for gems, uniques, rares, magic, bases, currency. Both games.

Follows WOKEPOET-1029 (PR 1634: pin, keywords, tabs).

Reference: Guy's in-game Earthshatter screenshot and the measured palette in `E:\Git\woke\scratch\game-tooltips\ref` (poe2-palette.md).

## Scope
- PoE 2 gem: icon top-left, name + "Attack" subtitle, support sockets top-right, underlined tags line, left-aligned properties with keyword labels, italic centred description, the game's tab look, stats in the game's blue, Corrupted, footer hint, the dark see-through panel.
- Game art from the game files (frame headers per rarity, separators); no hand-drawn stand-ins.
- Same for uniques, rares, magic, normal bases, currency in both games.
- Level breakdown (from gem / corruption / global) and Added Attack Time where we know them.
- Before/after screenshots against in-game references in both games.
