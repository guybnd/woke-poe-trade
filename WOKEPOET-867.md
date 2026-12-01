---
id: WOKEPOET-867
title: 'PoE 2 loot filter: league start mode + sticky steps'
status: In Progress
priority: Medium
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-01T14:06:08.307Z'
    comment: Created ticket.
    id: a-2026-12-01t14-06-08-307z
  - type: comment
    user: Agent
    comment: 'Pick page (all A built): https://claude.ai/artifact/Hkbx3mf3DTeaJrDhzzH5ER'
    date: '2026-12-01T14:08:43.008Z'
    selfAttested: true
    id: c-2026-12-01t14-08-43-008z
---
Port PoE 1's league start mode (PR 1344) and sticky steps (PR 1343) to the PoE 2 loot filter for 1.0 (Dec 11). Branch poe2-lf-start, worktree wt\poe2-lf-start.

- League start: PoE 2 has no league start date in any API (trade2 leagues, GGG leagues, poe.ninja index-state), so a table in poe2/league-start2.ts (Forbidden Rites = 2026-12-11 21:00 UTC, hour unconfirmed). NeverSink 2 read no stricter than Semi-strict; its hidden currency/fragment/rune steps shown; chip in editor + dock; settled from our own daily price record.
- Sticky steps: NeverSink 2 holds no prices, so only our own PoE 2 filter (shadow mode) gets them (shadow/step-hold2.ts).
