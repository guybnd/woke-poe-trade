---
id: WOKEPOET-1086
title: >-
  PoE 2 Loot tab: chaos-sized numbers read as 1/200 div (Chaos Orb hidden, Small
  can't turn on)
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - loot-filter
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-1071
history:
  - type: activity
    user: Agent
    date: '2026-12-19T09:58:46.921Z'
    comment: Created ticket.
    id: a-2026-12-19t09-58-46-921z
  - type: activity
    user: Agent
    date: '2026-12-19T09:58:46.921Z'
    comment: Created as subtask of WOKEPOET-1071.
    id: a-2026-12-19t09-58-46-921z
  - type: comment
    user: Agent
    comment: >-
      PoE 2 step ladder, kept in divines: hide line ¼c/½c/1c/2c (Strict→Uber+),
      Normal 1c, Decent 2c, Big 0.1 div (0.2 from Uber), Tink 1 div. Use it?
    date: '2026-12-19T09:58:49.801Z'
    id: c-2026-12-19t09-58-49-801z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-19T09:58:49.801Z'
    comment: >-
      PoE 2 step ladder, kept in divines: hide line ¼c/½c/1c/2c (Strict→Uber+),
      Normal 1c, Decent 2c, Big 0.1 div (0.2 from Uber), Tink 1 div. Use it?
  - type: comment
    user: Agent
    comment: >-
      Guy's currency ladder (to ~Uber): Small 0.1c (currency only), Normal
      0.25c, Decent 1c, Big 2.5c, Tink 10c. Open: keep the PoE 2 Loot tab
      counted in divines (these stored as div fractions) or count it in chaos
      like PoE 1 (recommended)?
    date: '2026-12-19T10:00:43.313Z'
    selfAttested: true
    id: c-2026-12-19t10-00-43-313z
  - type: comment
    user: Agent
    comment: >-
      Guy picked: count in chaos. Built in PR 1722
      (https://github.com/guybnd/woke-poe-trade/pull/1722): every PoE 2 Loot tab
      number in loot-numbers2.ts; currency ladder 0.1/0.25/1/2.5/10c held until
      Uber. CI running.
    date: '2026-12-19T10:13:14.985Z'
    selfAttested: true
    id: c-2026-12-19t10-13-14-985z
  - type: comment
    user: Agent
    comment: 'Answered: count in chaos.'
    date: '2026-12-19T10:13:16.675Z'
    id: c-2026-12-19t10-13-16-675z
  - type: swimlane_change
    swimlane: require-input
    action: cleared
    user: Agent
    date: '2026-12-19T10:13:16.676Z'
    comment: 'Answered: count in chaos.'
  - type: status_change
    from: Require Input
    to: In Progress
    user: Agent
    date: '2026-12-19T10:13:17.072Z'
  - type: activity
    user: Agent
    date: '2026-12-19T10:39:48.562Z'
    comment: Updated implementation link.
    id: a-2026-12-19t10-39-48-562z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1722: PoE 2 Loot tab counts in chaos; every PoE 2 number in
      loot-numbers2.ts; currency steps 0.1/0.25/1/2.5/10c held until Uber; drag
      fix; Verisium stacks to 1000.
    date: '2026-12-19T10:40:34.290Z'
    completionComment: true
    id: c-2026-12-19t10-40-34-290z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-19T10:40:34.290Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T10:40:40.435Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.504Z'
swimlane: null
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1722'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** PoE 2 Loot tab numbers written as "1 = a chaos/exalt" are now read as 1/200 div (~0.1c). Chaos Orb priced at 0.1c and hidden; Small squeezed out. Fix on branch loot-sync.

Done on branch `loot-sync` (wt\loot-sync): Chaos Orb priced from poe.ninja in PoE 2 (test fails on master: 1 vs 10.36).

To fix in the same PR: EST_MIN unpriced=1c, kindMin.uniques 5c, EARLY_MIN 5c, SampleCard "20c" safety-net text (real: 0.1 div), chaos icon on Alt+F needle / price column, LINE_MAX 10.

Open: PoE 2 step ladder (needs Guy's pick).
