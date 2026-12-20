---
id: WOKEPOET-1120
title: 'Craft (PoE 2): Well of Souls reveals normal mods too, unlimited rerolls'
status: In Progress
priority: None
effort: S
assignee: unassigned
tags:
  - craft
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-20T01:41:15.607Z'
    comment: Created ticket.
    id: a-2026-12-20t01-41-15-607z
  - type: activity
    user: Agent
    date: '2026-12-20T01:46:40.803Z'
    comment: >-
      Built on branch craft-well-pool (worktree wt\craft-well-pool, commit
      fe39f5588): wellChoices (desecrated + normal lines, lord omen keeps normal
      out), Normal rows in the Desecrated list, unlimited Well rerolls. Unit
      tests 47/47 pass locally; a new check fails on master (revealPool has no
      normal mods) and passes on the branch. CI and adversarial review running.
    id: a-2026-12-20t01-46-40-803z
  - type: activity
    user: Agent
    date: '2026-12-20T01:57:02.953Z'
    comment: Updated implementation link.
    id: a-2026-12-20t01-57-02-953z
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1756'
---
> **TL;DR:** The sim's Well of Souls only offered Abyss/lord mods; the game also offers the item's normal mods for that side. Fix the pool and the Desecrated chance list, and let the Well reroll as often as you like (for fun, not counted as steps).

- revealPool: normal side mods (not blocked by the item's groups) + desecrated mods; a lord omen keeps only that lord's mods.
- boneRows: show the normal ones too, with chance to be among the three.
- Well: after Abyssal Echoes, a "Reroll again" button (free, not a step).
- Weights between normal and Abyss mods aren't published: equal odds, flagged as open.
