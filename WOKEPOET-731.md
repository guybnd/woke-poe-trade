---
id: WOKEPOET-731
title: 'PoE2 2: item data + parser (from Exiled Exchange 2)'
status: Released
priority: High
effort: L
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-729
history:
  - type: activity
    user: Agent
    date: '2026-11-29T01:11:01.253Z'
    comment: Created ticket.
    id: a-2026-11-29t01-11-01-253z
  - type: activity
    user: Agent
    date: '2026-11-29T01:11:01.253Z'
    comment: Created as subtask of WOKEPOET-729.
    id: a-2026-11-29t01-11-01-253z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-11-29T03:37:35.352Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-11-29t03-37-35-352z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-11-29T03:37:35.352Z'
  - type: activity
    user: Agent
    date: '2026-11-29T03:45:07.132Z'
    comment: >-
      PoE2 data shipped on branch poe2-data (data/poe2/en, loader switch). Our
      parser can't read PoE2 copy text (client_strings keys differ in type, e.g.
      MAP_TIER). Asked Guy pick 5 on plan page
      https://claude.ai/artifact/BQqomoSTan2kKzcsjq69pZ: A vendor EE2
      parser+trade search into own folder feeding our UI (rec), B adapt our
      parser, C vendor EE2 price check window.
    id: a-2026-11-29t03-45-07-132z
  - type: activity
    user: Event Horizon
    date: '2026-11-29T04:08:38.432Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-11-29t04-08-38-432z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-11-29T04:08:38.437Z'
  - type: activity
    user: Agent
    date: '2026-11-29T07:36:52.808Z'
    comment: >-
      Data merged (PR 1132). Guy picked safe B. Reader PR
      https://github.com/guybnd/woke-poe-trade/pull/1143: Parser.ts
      useGameReader hook, parser/poe2/steps.ts list built from POE1_STEPS, PoE2
      client strings via renderer/scripts/build-poe2-client-strings.mjs. 26/27
      fixtures (Precursor tablets missing in data). Waiting CI then merge +
      finish.
    id: a-2026-11-29t07-36-52-808z
  - type: comment
    user: Agent
    comment: >-
      **Merged**: PoE2 data (PR 1132) and PoE2 item reader, safe B (PR 1143).
      26/27 PoE2 fixtures read; Precursor tablets missing from data.
    date: '2026-11-29T13:41:33.712Z'
    completionComment: true
    id: c-2026-11-29t13-41-33-712z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-11-29T13:41:33.712Z'
  - type: comment
    user: Agent
    comment: >-
      PoE2 data (PR 1132) + PoE2 item reader, safe B (PR 1143): per-game step
      lists, PoE1 list untouched, PoE2 steps and wording sheet; 26/27 PoE2
      fixtures. Release notes updated.
    completionComment: true
    date: '2026-11-29T13:41:39.812Z'
    id: c-2026-11-29t13-41-39-812z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-11-29T13:41:41.105Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:05.518Z'
needsAction: null
baselineCommit: 8289be3944ec8e037ccf214e1ae02b1146f21d66
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1143'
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
Pick A: borrow EE2's (MIT) PoE2 data and parser changes, credit it. English only (~5-10 MB). Own pipeline later.
