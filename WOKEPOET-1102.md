---
id: WOKEPOET-1102
title: 'Toolkit icon: should a new problem bring it back while dismissed?'
status: Todo
priority: None
effort: None
assignee: unassigned
tags:
  - polish
createdBy: Agent
updatedBy: Claude
parentId: WOKEPOET-1099
history:
  - type: activity
    user: Agent
    date: '2026-12-19T14:43:01.445Z'
    comment: Created ticket.
    id: a-2026-12-19t14-43-01-445z
  - type: activity
    user: Agent
    date: '2026-12-19T14:43:01.445Z'
    comment: Created as subtask of WOKEPOET-1099.
    id: a-2026-12-19t14-43-01-445z
  - type: comment
    user: Agent
    comment: >-
      Mocked on the pick page (section 3):
      https://claude.ai/artifact/DyJD2QXb1ehWoW2XgTR1e1. Icon row after restart
      / new problem / changed text for A, B (recommended), C. Found while
      reading health.ts: every hotkey problem shares the 'hotkeys' key, so under
      today's A a second clash while dismissed doesn't wake the icon.
    date: '2026-12-20T01:20:19.629Z'
    selfAttested: true
    id: c-2026-12-20t01-20-19-629z
  - type: activity
    user: System
    date: '2026-12-21T01:38:18.506Z'
    comment: >-
      Migrated from "Require Input" status to swimlane. Previous status
      "Grooming" restored.
    id: a-2026-12-21t01-38-18-506z
  - type: status_change
    from: Require Input
    to: Grooming
    user: System
    date: '2026-12-21T01:38:18.506Z'
  - type: activity
    user: Agent
    date: '2026-12-21T16:09:35.752Z'
    comment: >-
      Asked the user: Should a dismissed Toolkit icon come back only when the
      problem text changes?
    id: a-2026-12-21t16-09-35-752z
  - type: activity
    user: User
    date: '2026-12-21T16:10:16.194Z'
    comment: >-
      Answered "Should a dismissed Toolkit icon come back only when the problem
      text changes?": B: on changed text
    id: a-2026-12-21t16-10-16-194z
  - type: activity
    user: Agent
    date: '2026-12-21T16:10:18.636Z'
    comment: 'No longer waiting on the user: Guy picked B.'
    id: a-2026-12-21t16-10-18-636z
  - type: activity
    user: Agent
    date: '2026-12-21T16:10:23.575Z'
    comment: Updated description.
    id: a-2026-12-21t16-10-23-575z
  - type: comment
    user: Agent
    comment: 'Groomed: Guy picked B (wake only on changed problem text). Ready to build.'
    date: '2026-12-21T16:10:26.794Z'
    id: c-2026-12-21t16-10-26-794z
  - type: status_change
    from: Grooming
    to: Todo
    user: Agent
    date: '2026-12-21T16:10:26.795Z'
  - type: comment
    user: Claude
    date: '2026-12-27T23:08:26.689Z'
    comment: >-
      Board check 28 Dec 2026, against the native app. Still open in native: a
      problem brings the icon back once per kind, not when its text changes
      (crates/dock/src/play/tools/toolkit.rs).
    selfAttested: true
    id: c-2026-12-27t23-08-26-689z
needsAction: null
swimlane: null
promptReraised: 'require-input:Grooming'
prompt: null
promptAnswer:
  ask: >-
    Should a dismissed Toolkit icon come back only when the problem text
    changes?
  choice: 'B: on changed text'
  at: '2026-12-21T16:10:16.194Z'
  passive: false
  route: orchestrator
  message: >-
    The user answered the prompt on WOKEPOET-1102 ("Should a dismissed Toolkit
    icon come back only when the problem text changes?"): B: on changed text.
    Act on it.
---
> **TL;DR:** The Toolkit icon is the only place hotkey and game-file problems show (since PR 1729). **Guy picked B (2026-12-22):** a dismissed Toolkit icon comes back only when a problem's text differs from what was showing when it was dismissed.

## Background
Today (A, the safe default) any problem key the run hasn't shown yet brings the icon back, even while dismissed and at start-up, so an unfixed problem re-wakes it on every start. Also, every hotkey problem shares the 'hotkeys' key in `health.ts`, so a second clash while dismissed doesn't wake the icon today.

Mock: pick page section 3, https://claude.ai/artifact/DyJD2QXb1ehWoW2XgTR1e1

## Acceptance criteria
- [ ] On dismiss, remember the problem texts showing at that moment (persisted across restarts for the length of the dismiss).
- [ ] While dismissed, the icon comes back only when a problem's text is new or differs from the remembered set, including at start-up.
- [ ] An unchanged, unfixed problem does not bring the icon back after a restart.
- [ ] A second, different hotkey clash wakes the icon (compare by text, not just the shared 'hotkeys' key).
- [ ] Works the same in PoE 1 and PoE 2, with unit tests for restart / new problem / changed text.
- [ ] Polish only: no What's new line.
