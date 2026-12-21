---
id: WOKEPOET-1112
title: 'Challenges: where do the reward counts on the progress bar come from?'
status: Grooming
priority: None
effort: None
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: System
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
needsAction: null
swimlane: require-input
---
> **TL;DR:** The Challenges progress bar (pick CH1) has notches at the league reward counts, but the app has no list of them. For now the notches sit at 12, 24 and 36 of 40, scaled for other totals (`REWARD_AT` in `challenges/widget.ts`). Which source should it use?

The options:
- A small list in the app that's updated each league by hand.
- Read the counts from the challenge guide.
- No notches: just the bar.
