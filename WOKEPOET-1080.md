---
id: WOKEPOET-1080
title: >-
  Net worth, Sales, Session analytics: drop their own div/chaos switches for the
  unit pick
status: Todo
priority: None
effort: None
assignee: unassigned
tags:
  - feature
createdBy: Agent
updatedBy: Claude
parentId: WOKEPOET-1071
history:
  - type: activity
    user: Agent
    date: '2026-12-19T08:53:26.297Z'
    comment: Created ticket.
    id: a-2026-12-19t08-53-26-297z
  - type: activity
    user: Agent
    date: '2026-12-19T08:53:26.297Z'
    comment: Created as subtask of WOKEPOET-1071.
    id: a-2026-12-19t08-53-26-297z
  - type: comment
    user: Agent
    comment: >-
      Question for Guy: with Exalted or Chaos picked, should Net worth's table,
      PoE 2 Sales and Session analytics read (A) your unit under a divine and
      div from one divine up, (B) strictly your unit ("16,000 ex/h"), or (C)
      always divines? I recommend A.
    date: '2026-12-19T08:53:29.769Z'
    selfAttested: true
    id: c-2026-12-19t08-53-29-769z
  - type: comment
    user: Agent
    comment: >-
      Mocked on the pick page (section 6):
      https://claude.ai/artifact/DyJD2QXb1ehWoW2XgTR1e1. Still open on master:
      Net worth Each/Total coin buttons (ItemTable.vue) and PoE 2 Sales/Stash
      div|ex switch (WidgetSalesPoe2.vue, salesUnit). Session analytics' own
      switch already went in #1739 and reads strictly in the unit (B's way).
      Mocked A (recommended), B, C on a PoE 1 table and PoE 2 Sales.
    date: '2026-12-20T01:20:26.041Z'
    selfAttested: true
    id: c-2026-12-20t01-20-26-041z
  - type: activity
    user: System
    date: '2026-12-21T01:38:18.473Z'
    comment: >-
      Migrated from "Require Input" status to swimlane. Previous status
      "Grooming" restored.
    id: a-2026-12-21t01-38-18-473z
  - type: status_change
    from: Require Input
    to: Grooming
    user: System
    date: '2026-12-21T01:38:18.474Z'
  - type: activity
    user: Agent
    date: '2026-12-21T16:09:33.008Z'
    comment: >-
      Asked the user: With Exalted or Chaos picked, should Net worth and PoE 2
      Sales show your unit below a divine and divines from 1 div up?
    id: a-2026-12-21t16-09-33-008z
  - type: activity
    user: User
    date: '2026-12-21T16:09:47.874Z'
    comment: >-
      Answered "With Exalted or Chaos picked, should Net worth and PoE 2 Sales
      show your unit below a divine and divines from 1 div up?": A: unit, div
      from 1 up
    id: a-2026-12-21t16-09-47-874z
  - type: comment
    user: Agent
    comment: >-
      Guy picked A (2026-12-22): Divines picked → all in div. Exalted or Chaos
      picked → each number in your unit under a divine, div from one divine up
      (Net worth Each/Total cells get their own orb icon; analytics charts
      switch to div when their biggest value is ≥ 1 div). Remove Net worth's
      coin buttons (ItemTable.vue) and PoE 2 Sales/Stash div|ex switch
      (WidgetSalesPoe2.vue, salesUnit). Session analytics currently reads
      strictly in the unit (#1739): bring it in line with A.
    date: '2026-12-21T16:09:53.447Z'
    selfAttested: true
    pin: true
    id: c-2026-12-21t16-09-53-447z
  - type: activity
    user: Agent
    date: '2026-12-21T16:09:54.046Z'
    comment: 'No longer waiting on the user: Guy picked A.'
    id: a-2026-12-21t16-09-54-046z
  - type: activity
    user: Agent
    date: '2026-12-21T16:10:07.627Z'
    comment: Updated description.
    id: a-2026-12-21t16-10-07-627z
  - type: comment
    user: Agent
    comment: 'Groomed: Guy picked A. Ready to build.'
    date: '2026-12-21T16:10:10.992Z'
    id: c-2026-12-21t16-10-10-992z
  - type: status_change
    from: Grooming
    to: Todo
    user: Agent
    date: '2026-12-21T16:10:10.992Z'
  - type: comment
    user: Claude
    date: '2026-12-27T23:08:26.679Z'
    comment: >-
      Board check 28 Dec 2026, against the native app. Still open in native: PoE
      2 Sales has its own div switch (salesUnit in crates/net-worth).
    selfAttested: true
    id: c-2026-12-27t23-08-26-679z
needsAction: null
swimlane: null
promptReraised: 'require-input:Grooming'
prompt: null
promptAnswer:
  ask: >-
    With Exalted or Chaos picked, should Net worth and PoE 2 Sales show your
    unit below a divine and divines from 1 div up?
  choice: 'A: unit, div from 1 up'
  at: '2026-12-21T16:09:47.874Z'
  passive: false
  route: orchestrator
  message: >-
    The user answered the prompt on WOKEPOET-1080 ("With Exalted or Chaos
    picked, should Net worth and PoE 2 Sales show your unit below a divine and
    divines from 1 div up?"): A: unit, div from 1 up. Act on it.
---
> **TL;DR:** Net worth's item table (Each/Total), PoE 2 Sales and Session analytics each have their own div/chaos switch, and all three default to divines. Pick "where A" removes them so they follow your one unit. **Guy picked A (2026-12-22).**

Split out of WOKEPOET-1075 so the rest ships. The unit setting is worded "Prices under a divine: Exalted / Chaos / Divines".

## Decision: A
- Divines picked: all in div.
- Exalted or Chaos picked: each number in your unit under a divine, div from one divine up (net worth cells get their own orb icon; analytics charts pick div when their biggest value is a divine or more).

Mock: pick page section 6, https://claude.ai/artifact/DyJD2QXb1ehWoW2XgTR1e1

## Acceptance criteria
- [ ] Net worth's Each/Total coin buttons (ItemTable.vue) are gone; cells follow the unit pick per A, each with its own orb icon.
- [ ] PoE 2 Sales/Stash div|ex switch (WidgetSalesPoe2.vue, `salesUnit`) is gone; values follow the unit pick per A.
- [ ] Session analytics (switch removed in #1739, currently strictly in the unit) follows A: charts use div when their biggest value is ≥ 1 div.
- [ ] Old saved switch values are dropped or migrated without errors.
- [ ] Works in PoE 1 and PoE 2; tests cover all three unit picks.
- [ ] Polish only: no What's new line.
