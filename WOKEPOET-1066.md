---
id: WOKEPOET-1066
title: >-
  Jewel searcher: Rare jewels tab, build a weighted trade search by jewel type
  and mod tag (PoE 1 + PoE 2)
status: In Progress
priority: None
effort: L
assignee: unassigned
tags:
  - feature
createdBy: Agent
updatedBy: claude-code@guy-pc
history:
  - type: activity
    user: Agent
    date: '2026-12-18T13:37:48.612Z'
    comment: Created ticket.
    id: a-2026-12-18t13-37-48-612z
  - type: comment
    user: Agent
    comment: >-
      Pick page: https://claude.ai/artifact/S5egyuATELESUW4GjhPSar (6 questions;
      picks save on click). Building starts once every section is picked.
    date: '2026-12-18T13:37:52.093Z'
    selfAttested: true
    id: c-2026-12-18t13-37-52-093z
  - type: comment
    user: Agent
    comment: >-
      Picks (2026-12-18): where A (Rare jewels tab in Jewel searcher); layout B
      (tag list left, grid with a column per jewel) + a per-mod Min column
      beside Wt (Guy: min alongside or instead of weight); weight B (raw trade
      weights); start A (light build's tags, nothing pre-ticked); save A (named
      filters in tab, kept per build, also in Trade searches); poe1 B (Abyss
      jewels included from the start). Mock updated with the Min column.
    date: '2026-12-18T13:41:44.588Z'
    selfAttested: true
    pin: true
    id: c-2026-12-18t13-41-44-588z
  - type: status_change
    from: Require Input
    to: Todo
    user: Agent
    date: '2026-12-18T13:41:46.252Z'
  - type: comment
    user: Agent
    comment: >-
      Guy also asked for more character in the mod list. Mock updated: each tag
      gets an icon and colour (fire/cold/lightning match price-insight COLORS),
      shown on the tag rail and on each row, with a coloured row edge for the
      main tag and gem-coloured Ruby/Emerald/Sapphire columns.
    date: '2026-12-18T13:43:06.218Z'
    selfAttested: true
    id: c-2026-12-18t13-43-06-218z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-18T14:08:18.608Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-18t14-08-18-608z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-18T14:08:18.608Z'
needsAction: null
claim:
  holder: claude-code@guy-pc
  claimedAt: '2026-12-18T14:08:18.608Z'
  expiresAt: '2026-12-18T15:25:46.052Z'
---
> **TL;DR:** A new way to build and save a trade search for good rare jewels for your build: pick the jewel (Diamond = all pools, Ruby / Emerald / Sapphire, Time-Lost), filter mods by tag, tick Want/Must, weight them, save as a named filter. Waiting on picks.

## Ask (Guy, 2026-12-19)
Jewel page feature: split mods by tag and by which jewel can roll them (Diamond for all, Sapphire, Emerald, Ruby...), filter by tags, select mods, give weights, build and save a trade filter for nice jewels for the build.

## Pick page
https://claude.ai/artifact/S5egyuATELESUW4GjhPSar (source E:\Git\woke\scratch\jewel-builder\build.mjs)

Six questions: where it lives, layout (jewel strip + tag chips + Prefix/Suffix list recommended), what a weight means (0-100 scaled by top roll recommended), start from build tags, saving (named filters + Trade searches), PoE 1 scope (base jewels now, Abyss later).

## Facts checked
- PoE 2 Diamond item carries strjewel+dexjewel+intjewel tags, so it rolls all three pools.
- Mock mod rows are a sample; the real pool / per-jewel / tags come from game files when built.
