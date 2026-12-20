---
id: WOKEPOET-1118
title: 'Tag icons: real in-theme art instead of web glyphs (PoE 1 and PoE 2)'
status: Grooming
priority: Medium
effort: M
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: Agent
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
swimlane: require-input
needsAction: null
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
