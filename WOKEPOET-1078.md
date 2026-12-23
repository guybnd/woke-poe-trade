---
id: WOKEPOET-1078
title: 'PoE 1 Loot tab in divines: reset or convert your own steps?'
status: Todo
priority: None
effort: None
assignee: unassigned
tags:
  - feature
createdBy: Agent
updatedBy: Agent
parentId: WOKEPOET-1071
history:
  - type: activity
    user: Agent
    date: '2026-12-19T05:41:26.053Z'
    comment: Created ticket.
    id: a-2026-12-19t05-41-26-053z
  - type: activity
    user: Agent
    date: '2026-12-19T05:41:26.053Z'
    comment: Created as subtask of WOKEPOET-1071.
    id: a-2026-12-19t05-41-26-053z
  - type: comment
    user: Agent
    comment: >-
      PoE 1 Loot tab, once it is kept in divines: (A) reset your own PoE 1
      steps, Min price and own prices to fresh divine defaults, like PoE 2 (pick
      C), or (B) convert them at the day's rate, so nothing you see changes and
      they only stop drifting from then on? I'd go with B for PoE 1: chaos is
      PoE 1's price unit and hasn't inflated, so a reset would only cost you
      your settings. PoE 2 is being built with C as picked.
    date: '2026-12-19T05:41:30.173Z'
    id: c-2026-12-19t05-41-30-173z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-19T05:41:30.173Z'
    comment: >-
      PoE 1 Loot tab, once it is kept in divines: (A) reset your own PoE 1
      steps, Min price and own prices to fresh divine defaults, like PoE 2 (pick
      C), or (B) convert them at the day's rate, so nothing you see changes and
      they only stop drifting from then on? I'd go with B for PoE 1: chaos is
      PoE 1's price unit and hasn't inflated, so a reset would only cost you
      your settings. PoE 2 is being built with C as picked.
  - type: activity
    user: Agent
    date: '2026-12-21T16:07:06.497Z'
    comment: >-
      Asked the user: When the PoE 1 Loot tab moves to divines, convert your own
      steps at the day's rate rather than resetting them?
    id: a-2026-12-21t16-07-06-497z
  - type: activity
    user: User
    date: '2026-12-23T08:38:55.633Z'
    comment: >-
      Answered "When the PoE 1 Loot tab moves to divines, convert your own steps
      at the day's rate rather than resetting them?": leave them at c value no?
    id: a-2026-12-23t08-38-55-633z
  - type: comment
    user: Agent
    comment: >-
      Guy's answer (2026-12-23): "leave them at c value no?" Decision: don't
      reset or convert the user's own PoE 1 Loot tab steps, Min price and own
      prices. They stay at the chaos values the user set. PoE 1 chaos hasn't
      inflated, so nothing the user sees changes. Builder: if moving the PoE 1
      tab to divines makes keeping chaos values awkward, put that on the PR
      rather than resetting.
    date: '2026-12-23T08:39:13.867Z'
    selfAttested: true
    pin: true
    id: c-2026-12-23t08-39-13-867z
  - type: activity
    user: Agent
    date: '2026-12-23T08:39:14.375Z'
    comment: >-
      No longer waiting on the user: Guy answered: keep own PoE 1 steps at their
      chaos values.
    id: a-2026-12-23t08-39-14-375z
swimlane: null
needsAction: null
promptReraised: 'require-input:Todo'
prompt: null
promptAnswer:
  ask: >-
    When the PoE 1 Loot tab moves to divines, convert your own steps at the
    day's rate rather than resetting them?
  choice: leave them at c value no?
  at: '2026-12-23T08:38:55.633Z'
  passive: false
  route: orchestrator
  message: >-
    The user answered the prompt on WOKEPOET-1078 ("When the PoE 1 Loot tab
    moves to divines, convert your own steps at the day's rate rather than
    resetting them?"): leave them at c value no?. Act on it.
---
> **TL;DR:** The PoE 2 Loot tab moves to divines with fresh defaults (your pick C). PoE 1's Loot tab steps are in chaos, which barely drifts. When PoE 1 moves to divines too (pick poe1 A), should your own PoE 1 steps reset to new divine defaults, or be converted at the day's rate so nothing you see changes?
