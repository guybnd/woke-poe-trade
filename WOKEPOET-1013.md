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
    id: a-2026-12-15t07-34-50-637z
  - type: comment
    user: Agent
    comment: >-
      Mock (interactive canvas):
      https://claude.ai/artifact/5ZU84JEqXjWcNQ6F9gwwW2


      The Weights page with a new "Lean towards your build" card (bias chips
      −4..+4 per group, PoB vs "you" source markers, back to the build's values)
      and a Jackpot line control (default 18). 12 test drops re-score live with
      points shown as unbiased → biased and a verdict (Now hidden / Now shown /
      Louder / Quieter / Jackpot: still shows). Example: Alpha Talisman (T1,
      ilvl 86, mod tier 4) scores 19 before the bias, so it still shows at
      Talismans −4; Jade Talisman goes from 10 to 6 and hides.
    date: '2026-12-15T07:37:30.445Z'
    selfAttested: true
    pin: true
    id: c-2026-12-15t07-37-30-445z
  - type: comment
    user: Agent
    comment: >-
      Mock is up (link in the pinned comment). To settle before Todo: 1) Group
      by class only, or by class plus armour defence type (as in the mock)? 2)
      Jackpot line default 18 (out of a max of 21 unbiased)? 3) Should a
      negative bias move the item against the line (mock), only lower its look,
      or both? 4) Do the five steps −4/−2/0/+2/+4 feel right, or should they be
      named levels (Skip / Less / Even / More / Focus)?
    date: '2026-12-15T07:37:34.982Z'
    id: c-2026-12-15t07-37-34-982z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-15T07:37:34.982Z'
    comment: >-
      Mock is up (link in the pinned comment). To settle before Todo: 1) Group
      by class only, or by class plus armour defence type (as in the mock)? 2)
      Jackpot line default 18 (out of a max of 21 unbiased)? 3) Should a
      negative bias move the item against the line (mock), only lower its look,
      or both? 4) Do the five steps −4/−2/0/+2/+4 feel right, or should they be
      named levels (Skip / Less / Even / More / Focus)?
  - type: activity
    user: Agent
    date: '2026-12-21T16:07:05.963Z'
    comment: >-
      Asked the user: Build the rare-score build bias as mocked: class + armour
      type groups, jackpot line at 18, negative bias moves the line, steps
      −4..+4?
    id: a-2026-12-21t16-07-05-963z
  - type: activity
    user: User
    date: '2026-12-23T08:39:05.436Z'
    comment: >-
      Answered "Build the rare-score build bias as mocked: class + armour type
      groups, jackpot line at 18, negative bias moves the line, steps −4..+4?":
      Let me look first
    id: a-2026-12-23t08-39-05-436z
  - type: activity
    user: Agent
    date: '2026-12-23T08:39:21.411Z'
    comment: >-
      Asked the user: After looking at the mock, build the rare-score build bias
      as it is shown?
    id: a-2026-12-23t08-39-21-411z
swimlane: require-input
needsAction: null
promptReraised: 'require-input:Grooming'
prompt:
  kind: decision
  ask: 'After looking at the mock, build the rare-score build bias as it is shown?'
  why: The four design choices need your OK before it moves to Todo.
  recommendation: >-
    Build as mocked. Even with Talismans at −4, the Alpha Talisman still shows
    because its unbiased score (19) clears the 18 line, while the weaker Jade
    Talisman (10 → 6) hides.
  tldr: >-
    The mock shows a "Lean towards your build" card on the Weights page, with 12
    test drops that re-score live as you change the bias. Approve to build it as
    shown, or say what to change.
  options:
    - Build as mocked
    - Change something (I'll say)
    - Not now
  raisedBy: orchestrator
  raisedAt: '2026-12-23T08:39:21.411Z'
  raisedAtStatus: Grooming
  detail: >-
    **Mock:** https://claude.ai/artifact/5ZU84JEqXjWcNQ6F9gwwW2


    What it shows:

    1. Groups by class plus armour defence type (str / dex / int / hybrids).

    2. Jackpot line at 18 out of 21 unbiased: a rare at or above it always
    shows.

    3. A negative bias moves an item's score against the line, so it can hide
    (only below the jackpot line).

    4. Bias steps −4 / −2 / 0 / +2 / +4.
promptAnswer: null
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
