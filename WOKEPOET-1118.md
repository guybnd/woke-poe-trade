---
id: WOKEPOET-1118
title: 'Tag icons: real in-theme art instead of web glyphs (PoE 1 and PoE 2)'
status: Released
priority: Medium
effort: M
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-20T01:32:46.851Z'
    comment: Created ticket.
    id: a-2026-12-20t01-32-46-851z
  - type: comment
    user: Agent
    comment: >-
      Pick the tag icon look and how far it reaches:
      https://claude.ai/artifact/EB99tXUWANLPzsK85S1xJP (A recommended: the
      passive tree's mastery emblems, one per tag, in both games).
    date: '2026-12-20T01:32:49.311Z'
    id: c-2026-12-20t01-32-49-311z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-20T01:32:49.311Z'
    comment: >-
      Pick the tag icon look and how far it reaches:
      https://claude.ai/artifact/EB99tXUWANLPzsK85S1xJP (A recommended: the
      passive tree's mastery emblems, one per tag, in both games).
  - type: activity
    user: Agent
    date: '2026-12-20T03:56:49.011Z'
    comment: Updated implementation link.
    id: a-2026-12-20t03-56-49-011z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1759 (picks: set B, reach A). Tag icons now use each game's
      own passive node art, drawn round with the game's rim. They show on the
      Jewel searcher chips, Megalomaniac and Pale group heads and rows, the Rare
      jewels rail and mod column (including the new Meta tag), and Loot's build
      type chip. Armour, Evasion, Energy Shield and Resistance each have their
      own art, as do Curse and Aura. Energy Shield no longer shows Attack's
      icon. Megalomaniac skill kinds that have their own passive show it. Proof:
      tag-icons.test.ts plus fake-game art checks in PoE 1 and PoE 2. All of
      these fail on master's code and pass on the branch.
    date: '2026-12-20T03:56:52.582Z'
    completionComment: true
    id: c-2026-12-20t03-56-52-582z
  - type: swimlane_change
    swimlane: require-input
    action: cleared
    user: Agent
    date: '2026-12-20T03:56:52.582Z'
  - type: status_change
    from: Grooming
    to: Ready
    user: Agent
    date: '2026-12-20T03:56:52.582Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-20T03:56:56.642Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.099Z'
swimlane: null
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1759'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** The Jewel searcher's tag chips use Font Awesome glyphs that look cheap, and seven tags share two icons. Pick page with four looks is up; Guy picks, then we build one shared tag icon set.

## Problem
- All tag icons come from one table: `megalo/rare/tags.ts` (`RARE_TAGS` + `tagLook()`), used by `JewelTagChip.vue` (Megalomaniac + Pale Sovereign chips), Megalomaniac and Pale group heads, and the Rare jewels tag column. Both games.
- Duplicates: Armour, Evasion, Resistance -> one shield; Curse, Aura -> one eye.
- Bug: `tagLook('Energy Shield')` returns Attack (fa-khanda, grey) because Defence's `from` has "Energy shield" (lower-case) and Attack's regex matches `\bshield\b`. Fix in the build whichever look is picked.
- Same generic glyphs elsewhere: Loot build type chip (`loot-filter/BuildSection.vue` ARCH_ICONS: caster hat, melee fist, bow target, minion skull). Other reuse (skull = Ritual / waystone effect, droplet = anoints, shield = Base rank) is not tags and stays.
- No tag icons in craft, tooltip keywords (colour only), price check, menus.

## Art sources
- PoE 1: GGG's skilltree-export (mastery-active-selected sprite: an emblem per Fire/Cold/Lightning/Chaos/Physical/Attack/Caster/Minion/Critical/Curse/Life/Mana/Armour/Evasion/Energy/Resistances/Charges/Attributes/Bow...; skills sprite for passive node art).
- PoE 2: GGG's poe2 tree export (already used; `public/images/poe2-tree/icons.png` ships). No mastery emblems in PoE 2.
- Ship as extracted copies (decisions.md), like poe-ui/.

## Options on the page
A (rec) mastery emblems both games; B each game's passive node art; C drawn line set in bronze ring; D coloured words. Q2: one shared set everywhere a tag shows (rec) vs Jewel searcher only.

Pick page: https://claude.ai/artifact/EB99tXUWANLPzsK85S1xJP (slug 6ab143d0-4f60-4d7a-aa5b-873cec21f87c). Source: E:\Git\woke\scratch\iconography (build.mjs, cut.py, icons/).
