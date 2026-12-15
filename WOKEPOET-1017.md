---
id: WOKEPOET-1017
title: >-
  Craft helper: hovered item's tiers, free affixes, what each
  currency/essence/omen can add (PoE 1 + PoE 2)
status: Todo
priority: High
effort: XL
assignee: unassigned
tags:
  - feature
createdBy: Agent
updatedBy: Event Horizon
history:
  - type: activity
    user: Agent
    date: '2026-12-15T16:27:26.030Z'
    comment: Created ticket.
    id: a-2026-12-15t16-27-26-030z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-15T16:27:27.503Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-15t16-27-27-503z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-15T16:27:27.504Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-15T16:58:20.793Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-15t16-58-20-793z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-15T16:58:20.797Z'
needsAction: null
---
> **TL;DR** A new Craft tool like LazyPoe2 (github.com/andyanthoine/LazyPoe2): hover an item, press a key, see its prefixes/suffixes with tiers, free slots, every mod that can still roll (tier range at the item level, chance from spawn weights), and what each currency, essence and omen would add or remove. Works in PoE 1 and PoE 2. First version takes LazyPoe2's layout; Guy redesigns it later.

## Asked by Guy (2026-12-16)
"lets add something like this to integrate with the rest of our tools. think how to do it scalably by understanding all the available mods etc and each currencies function. we can get inspiration from their UI for starters but we will redesign it later."

## Licence note
LazyPoe2 is GPL-3.0; this repo is MIT. Nothing is copied from it: ideas and layout only, logic written fresh on our own game-data files.

## Design (scalable)
1. **One mod-pool format for both games.** PoE 2 already has `public/data/poe2/mod-tiers.json` (gen, family, level, text, name, weight, tier, tiers + essences + desecrated). PoE 1 gets the same row format in a new `public/data/craft-mods.json`, built from the game files (PoE 1 ships real spawn weights).
2. **Currencies as data, not code.** A rule table per game: each currency/omen says which rarity it takes, what it does (add / remove / reroll / upgrade / reforge), slot side, min mod level (Greater/Perfect), destructive or not. One engine reads it, so a new currency is one table row.
3. **Engine** (`craft/engine.ts`, pure, unit tested): item state (rarity, ilvl, existing mods with family/gen, affix limits) + action → can it be used, what's removed, the pool of mods it can add with chance = weight / total weight.
4. **Tool UI**: header, prefixes/suffixes with tiers, free slots, currency bar, "can add" lists with chances, tier ladder tooltip, essences, omens, prices.
