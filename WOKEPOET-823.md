---
id: WOKEPOET-823
title: Adopt NeverSink 8.21.2 in the PoE 1 loot filter
status: Ready
priority: High
effort: M
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-01T00:25:00.663Z'
    comment: Created ticket.
    id: a-2026-12-01t00-25-00-663z
  - type: comment
    user: Agent
    comment: >-
      Picks for Guy (5 questions) on
      https://claude.ai/artifact/1HDBMpQsnqkfjkshSHdtJu
    date: '2026-12-01T00:25:06.664Z'
    id: c-2026-12-01t00-25-06-664z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-01T00:25:06.664Z'
    comment: >-
      Picks for Guy (5 questions) on
      https://claude.ai/artifact/1HDBMpQsnqkfjkshSHdtJu
  - type: activity
    user: Agent
    date: '2026-12-01T01:18:23.472Z'
    comment: >-
      Guy (via coordinator): retire NeverSink now and adopt 8.21.2's ideas in
      our own filter. Pick page reframed (magic, rares, ranks, exotic). PR 1295
      builds option A of each:
      https://github.com/guybnd/woke-poe-trade/pull/1295. Retirement PR on
      branch filter/retire-neversink (part of WOKEPOET-764).
    id: a-2026-12-01t01-18-23-472z
  - type: comment
    user: Agent
    comment: >-
      PR 1295 merged (ideas: exotic, ranks, magic floor; picks A/A/A). PR 1297
      merged (NeverSink retired). Open: whites-only plain cut on
      filter/magic-no-plain-cut, waiting on Guy's size budget call.
    date: '2026-12-01T01:56:07.200Z'
    completionComment: true
    id: c-2026-12-01t01-56-07-200z
  - type: swimlane_change
    swimlane: require-input
    action: cleared
    user: Agent
    date: '2026-12-01T01:56:07.200Z'
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-01T01:56:07.200Z'
swimlane: null
needsAction: null
---
> **TL;DR:** NeverSink 8.21.2 (out 2026-11-30) splits tiered gear into rare rules (t5r1) and magic rules (t5r1m, any4m) and drops whites. Our Gear table only reads t\dr\d / any\d, so on 8.21.2 Magic off still shows magic and the table's NeverSink lines are wrong. Picks pending on https://claude.ai/artifact/1HDBMpQsnqkfjkshSHdtJu

## Findings (research, no code yet)
- gear.ts RANK_TIER / ANY_TIER miss the new `...m` tiers, so NeverSink's magic rules stay live behind our table. 43 of 2944 filter tests fail with 8.21.2 fixtures (12 files); gear table + item tiers preset are real breaks, the rest are retier expectations.
- Rare tiered rules are Rarity Rare only now; whites no longer shown by the matrix. Our table still shows a white Twilight Regalia t2 NeverSink hides.
- Magic lines now one step stricter than rare (Regular: magic r1 from T3, r2 from T4, r3 T5 only).
- Sections renumbered: [0901] Fractured new, Incursion/Temple Mods section removed, Fractured moved out of 13xx. Tags gone: exoticmods incursion*, stygian86/stygianmirage, specialclasses, strandedfractured, rr t4, rare->exotic->veiled t4. New: exotic->fractured exoticmodfracture.
- names.ts lacks plain names for the 10 new tags (tag-names test).
- Rank moves vs our base-ranks.json: Arcanist Slippers, Mind Cage, Moonlit Circlet r2→r3; Opal Ring out of r2; Conjurer Boots/Gloves, Samite Slippers, Solaris Circlet out of r3. Crystal Belt + Opal Ring now NeverSink exotic t3/t4; our own filter hides them at area 45.
- No new classes, sounds or styles. New bases: Originator's/Primordial Exalted Orb (8.21.1), already in our lists.
- The editor offers the 8.21.2 update once a day, so players can hit the break now.

Probe worktree: E:\Git\woke\wt\ns-8212-probe (fixtures swapped locally, not committed). Test log: E:\Git\woke\scratch\ns-8212\tests-on-8.21.2.log
