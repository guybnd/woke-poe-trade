---
id: WOKEPOET-1112
title: 'Challenges: where do the reward counts on the progress bar come from?'
status: Require Input
priority: None
effort: None
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: Agent
parentId: WOKEPOET-1110
history:
  - type: activity
    user: Agent
    date: '2026-12-19T17:59:28.031Z'
    comment: Created as subtask of WOKEPOET-1110.
---
> **TL;DR:** The Challenges progress bar (pick CH1) has notches at the league reward counts, but the app has no list of them. For now the notches sit at 12, 24 and 36 of 40, scaled for other totals (`REWARD_AT` in `challenges/widget.ts`). Which source should it use?

The options:
- A small list in the app that's updated each league by hand.
- Read the counts from the challenge guide.
- No notches: just the bar.
