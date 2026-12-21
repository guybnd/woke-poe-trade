---
id: WOKEPOET-1066
title: >-
  Jewel searcher: Rare jewels tab, build a weighted trade search by jewel type
  and mod tag (PoE 1 + PoE 2)
status: Released
priority: None
effort: L
assignee: unassigned
tags:
  - feature
createdBy: Agent
updatedBy: You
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
  - type: activity
    user: Agent
    date: '2026-12-18T15:24:27.909Z'
    comment: Updated implementation link.
    id: a-2026-12-18t15-24-27-909z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1701 (c3a979f11): a Rare jewels tab in the Jewel searcher,
      PoE 1 and PoE 2.

      - Tags with icons and colours, and a mod grid with a column per jewel.

      - Want/Must ticks, a Min and a raw weight per mod, Count or Weight mode.

      - Named filters saved per build.

      - Pools: Time-Lost (PoE 2) and Abyss (PoE 1).

      - PoE 1 jewel pools come from the new public/data/jewel-mods.json.

      - soul-cores.json moved to public/data to keep All JS under 7100 KB.


      Open:

      - No run against the live trade site yet (weighted sum v2, trade2).

      - PoE 2 Time-Lost trade ids are unverified.

      - PoE 2 has no build import, so no tags are lit on open.
    date: '2026-12-18T15:24:32.157Z'
    completionComment: true
    id: c-2026-12-18t15-24-32-157z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-18T15:24:32.157Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-18T15:24:33.953Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.706Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1701'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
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
