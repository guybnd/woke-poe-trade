---
id: WOKEPOET-1102
title: 'Toolkit icon: should a new problem bring it back while dismissed?'
status: Grooming
priority: None
effort: None
assignee: unassigned
tags:
  - polish
createdBy: Agent
updatedBy: System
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
needsAction: null
swimlane: require-input
---
> **TL;DR:** PR 1729 removed the toolbar's hotkey warning, so the Toolkit icon is now the only place hotkey problems show. The safe default is built: any problem not shown yet this run brings a dismissed Toolkit icon back, including problems found at start-up. Keep it, or make it quieter?

Since PR 1729 (shell polish, WOKEPOET-1099), the Toolkit icon on the icon row is the only place hotkey and game-file problems show.

The icon can only be dismissed for a while (an hour, today), never for good. Before this change, a new problem woke the icon only after the first 20 s of a run, so a timed dismiss that was still running at start-up could hide start-up problems completely.

**Built now (safe default):** a problem key the run hasn't shown yet brings the icon back, even while it is dismissed and even at start-up. This works the same in PoE 1 and PoE 2. The downside: if you dismiss it for today and restart, an unfixed problem brings it back on every start.

**Options:**
- A: keep this.
- B: wake only when the problem text changes from what was showing when you dismissed it.
- C: let you dismiss Toolkit for good, and accept that problems may then show nowhere.
