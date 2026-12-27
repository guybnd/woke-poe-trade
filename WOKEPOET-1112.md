---
id: WOKEPOET-1112
title: 'Challenges: where do the reward counts on the progress bar come from?'
status: Todo
priority: None
effort: None
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: Claude
parentId: WOKEPOET-1110
history:
  - type: activity
    user: Agent
    date: '2026-12-19T17:59:28.031Z'
    comment: Created ticket.
    id: a-2026-12-19t17-59-28-031z
  - type: activity
    user: Agent
    date: '2026-12-19T17:59:28.031Z'
    comment: Created as subtask of WOKEPOET-1110.
    id: a-2026-12-19t17-59-28-031z
  - type: comment
    user: Agent
    comment: >-
      Mocked on the pick page (section 4):
      https://claude.ai/artifact/DyJD2QXb1ehWoW2XgTR1e1. A hand list per league,
      unknown league = no notches (recommended); B read from the guide (it
      doesn't list them today, so no notches until it does); C no notches. PoE 1
      only.
    date: '2026-12-20T01:20:21.833Z'
    selfAttested: true
    id: c-2026-12-20t01-20-21-833z
  - type: activity
    user: System
    date: '2026-12-21T01:38:18.535Z'
    comment: >-
      Migrated from "Require Input" status to swimlane. Previous status
      "Grooming" restored.
    id: a-2026-12-21t01-38-18-535z
  - type: status_change
    from: Require Input
    to: Grooming
    user: System
    date: '2026-12-21T01:38:18.535Z'
  - type: activity
    user: Agent
    date: '2026-12-21T16:09:38.469Z'
    comment: >-
      Asked the user: Challenges bar reward notches: keep a hand-made list per
      league in the app?
    id: a-2026-12-21t16-09-38-469z
  - type: activity
    user: User
    date: '2026-12-21T16:10:30.329Z'
    comment: >-
      Answered "Challenges bar reward notches: keep a hand-made list per league
      in the app?": A: hand list
    id: a-2026-12-21t16-10-30-329z
  - type: activity
    user: Agent
    date: '2026-12-21T16:10:33.389Z'
    comment: 'No longer waiting on the user: Guy picked A.'
    id: a-2026-12-21t16-10-33-389z
  - type: activity
    user: Agent
    date: '2026-12-21T16:10:37.407Z'
    comment: Updated description.
    id: a-2026-12-21t16-10-37-407z
  - type: comment
    user: Agent
    comment: >-
      Groomed: Guy picked A (hand list per league, unknown league = no notches).
      Ready to build.
    date: '2026-12-21T16:10:42.301Z'
    id: c-2026-12-21t16-10-42-301z
  - type: status_change
    from: Grooming
    to: Todo
    user: Agent
    date: '2026-12-21T16:10:42.301Z'
  - type: comment
    user: Claude
    date: '2026-12-27T23:08:26.736Z'
    comment: >-
      Board check 28 Dec 2026, against the native app. Still open in native: the
      marks are still guessed at 12, 24 and 36
      (crates/challenges/src/progress.rs).
    selfAttested: true
    id: c-2026-12-27t23-08-26-736z
needsAction: null
swimlane: null
promptReraised: 'require-input:Grooming'
prompt: null
promptAnswer:
  ask: 'Challenges bar reward notches: keep a hand-made list per league in the app?'
  choice: 'A: hand list'
  at: '2026-12-21T16:10:30.329Z'
  passive: false
  route: orchestrator
  message: >-
    The user answered the prompt on WOKEPOET-1112 ("Challenges bar reward
    notches: keep a hand-made list per league in the app?"): A: hand list. Act
    on it.
---
> **TL;DR:** The Challenges progress bar (pick CH1) has notches at the league reward counts, but the app has no list of them; today they're guessed at 12, 24 and 36 of 40 (`REWARD_AT` in `challenges/widget.ts`). **Guy picked A (2026-12-22):** a small hand-made list per league in the app; an unknown league shows no notches. PoE 1 only.

Mock: pick page section 4, https://claude.ai/artifact/DyJD2QXb1ehWoW2XgTR1e1

## Acceptance criteria
- [ ] A per-league table of reward counts (keyed by league name) replaces the guessed `REWARD_AT` notches.
- [ ] Filled in for the current PoE 1 league (3.30 Covens of Umbra), with the source noted next to the data.
- [ ] A league not in the table shows the plain bar with no notches (no guessing, no error).
- [ ] PoE 2 unaffected (no notches).
- [ ] Unit test for a known league, an unknown league and a total other than 40.
- [ ] Polish only: no What's new line.
