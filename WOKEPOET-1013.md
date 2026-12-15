---
id: WOKEPOET-1013
title: >-
  Gearing: bias the rare score towards my build (per class/slot), with a jackpot
  floor
status: Grooming
priority: Medium
effort: M
assignee: unassigned
tags:
  - feature
  - loot-filter
  - poe2
  - pob
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-15T07:34:50.637Z'
    comment: Created ticket.
---
> **TL;DR:** Let the Weights rare score lean towards your build. Each item class or slot gets a bias (e.g. Talismans −4, your armour type +3), filled in from PoB and changeable by hand. A jackpot floor means a rare that would be a top drop for anyone still shows, whatever the bias.

## Why
Guy: "bias towards items for my own build... if I care less about talismans altogether", while still seeing very valuable items. Today the only build-side lever for rares is `hideWeapons` (all or nothing per weapon class). The Weights score (`loot-filter/poe2/weights2.ts` `score()`) is base rank + item level band + unid mod tier, the same for every class.

## Hard limit
A filter can't read mods on unidentified rares. "My build" can only mean *which classes, slots and bases* you care about (class, base, ilvl, rarity, unid tier, quality, sockets). Not rolls.

## Proposal
1. **Bias term**: `Weights2.bias` maps class/slot group → points (−6..+6), added to `score()`. Groups: each weapon class (incl. Talismans), off-hands, armour by attribute type (str / dex / int / hybrids) per slot, rings, amulets, belts, jewels.
2. **Auto from the PoB build** (`build-input2.ts`): weapon class you wield +, other weapon classes −, armour of your attribute type +, other types −, jewellery 0. Manual chips ("care less / don't care / care more") override each group. Overrides survive build changes.
3. **Jackpot floor**: a second, higher line. A rare whose *unbiased* score clears it always shows, at full loudness. Bias can lower a rare to "shows quietly" but never hides a top drop.
4. **Only rares are affected**: the bias stays inside the Weights rules. Uniques, currency, NeverSink's top bases, over-quality lines and the price ruler are not affected.
5. Option to try: a negative bias lowers the look (sound/beam) instead of moving the line.

## UI
- Weights page (`Loot2Weights.vue`): a row of bias chips per group, pre-filled from the build, with a "from your build" marker and a reset.
- A jackpot line control next to the line.
- Test drops show the before and after for a biased class (e.g. a talisman at ilvl 84 with unid tier 1 still shows; a talisman at ilvl 75 with unid tier 4 now hides).

## Filter cost
Splitting by class multiplies the Weights rule blocks. Group classes that share a bias into one `Class ==` condition, and check the filter size and block count stay reasonable.

## Both games
PoE 1's rare score has the same structure: give it a matching bias (or a game check if it's left out), plus tests with a real item from each game. Share strings (`share2.ts`) and `normalizeWeights2` must carry and validate `bias`.

## Open questions for grooming
- Group granularity: by class only, or class plus armour attribute type?
- Jackpot floor default: an unbiased score of e.g. 16 (rank T1 + ilvl 86 + unid tier 1)?
- Negative bias: move the line, lower the look, or both?
- What's new line (feature), with a spot on the Weights page.

## Related
- WOKEPOET-1011 (Weights on by default and PoE 2 defaults) is in progress and touches `Weights2` defaults and migrations: land it first, or build on it.
