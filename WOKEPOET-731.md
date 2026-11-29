---
id: WOKEPOET-731
title: 'PoE2 2: item data + parser (from Exiled Exchange 2)'
status: Todo
priority: High
effort: L
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Agent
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
needsAction: null
---
Pick A: borrow EE2's (MIT) PoE2 data and parser changes, credit it. English only (~5-10 MB). Own pipeline later.
