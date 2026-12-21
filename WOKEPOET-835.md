---
id: WOKEPOET-835
title: 'PoE 2: PoB Character tab (your character from its PoB import)'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T01:20:00.920Z'
    comment: Created ticket.
    id: a-2026-12-01t01-20-00-920z
  - type: comment
    user: Agent
    comment: >-
      Pick page (character source, several imports, extras, Ctrl+Space):
      https://claude.ai/artifact/68hTDrUsCBy8KMsZFVMXUr — A built in PR 1296.
    date: '2026-12-01T01:23:13.640Z'
    selfAttested: true
    id: c-2026-12-01t01-23-13-640z
  - type: comment
    user: Agent
    comment: >-
      PR 1296 merged (review done, CI green). Picks pending on
      https://claude.ai/artifact/68hTDrUsCBy8KMsZFVMXUr
    date: '2026-12-01T01:34:03.202Z'
    completionComment: true
    id: c-2026-12-01t01-34-03-202z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T01:34:03.202Z'
  - type: comment
    user: Agent
    comment: >-
      PoE 2 Character tab merged: character = its PoB (PoE 2) import,
      tree/gear/jewels/skills compare, Show on tree, Ctrl+Space card. Picks
      pending on the pick page.
    completionComment: true
    date: '2026-12-01T01:34:12.999Z'
    id: c-2026-12-01t01-34-12-999z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T01:34:14.607Z'
  - type: comment
    user: Agent
    comment: >-
      Guy's picks read: all A, extras B → built in PR
      https://github.com/guybnd/woke-poe-trade/pull/1310
    date: '2026-12-01T02:03:13.136Z'
    selfAttested: true
    id: c-2026-12-01t02-03-13-136z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:04.398Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1296'
swimlane: null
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
Feature map row builds-character-tab (Guy picked Build, 2026-12-01). PoE 2 characters aren't readable by cookie login (WOKEPOET-800) and GGG's OAuth registration is closed, so option A: the character is the build PoB (PoE 2) imported from it (<Import lastCharacterHash> = sha1(name)). PR https://github.com/guybnd/woke-poe-trade/pull/1296. Source question (A PoB import / B poe.ninja profile / C wait for OAuth) on a pick page.
