---
id: WOKEPOET-823
title: Adopt NeverSink 8.21.2 in the PoE 1 loot filter
status: Released
priority: High
effort: M
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: You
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
  - type: comment
    user: Agent
    comment: >-
      NeverSink 8.21.2 ideas in our own filter: PR 1295 (Crystal Belt + Opal
      Ring exotic, 8 rank moves; picks exotic A, ranks A, rares A) and PR 1315
      (plain magic takes no crafting cut and is weighted by its own drop tiers,
      floor removed, size budget 6.5 MB per Guy). NeverSink retired in PR 1297.
    completionComment: true
    date: '2026-12-01T03:16:02.733Z'
    id: c-2026-12-01t03-16-02-733z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T03:16:18.664Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.306Z'
swimlane: null
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1315'
diffSummary:
  - file: release-next-notes.md
    additions: 1
    deletions: 0
  - file: renderer/src/web/woke/loot-filter/CurrencyCard.vue
    additions: 3
    deletions: 2
  - file: renderer/src/web/woke/loot-filter/currency-weights.ts
    additions: 83
    deletions: 17
  - file: renderer/src/web/woke/loot-filter/unique-classes.ts
    additions: 8
    deletions: 2
  - file: renderer/test/woke/filter-loot-special-rolls.test.ts
    additions: 45
    deletions: 6
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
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
