---
id: WOKEPOET-796
title: PoE 2 areas data file (F4)
status: In Progress
priority: None
effort: M
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Agent
parentId: WOKEPOET-729
history:
  - type: activity
    user: Agent
    date: '2026-11-30T14:41:02.145Z'
    comment: Created ticket.
    id: a-2026-11-30t14-41-02-145z
  - type: activity
    user: Agent
    date: '2026-11-30T14:41:02.145Z'
    comment: Created as subtask of WOKEPOET-729.
    id: a-2026-11-30t14-41-02-145z
  - type: activity
    user: Agent
    date: '2026-11-30T14:47:23.250Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1228 open; adversarial
      review done and fixed; waiting on CI.
    id: a-2026-11-30t14-47-23-250z
---
Wave 1 foundation F4 of the PoE 2 plan. data/poe2/areas.json keyed by Client.txt area id (acts, interludes, towns, hideouts, waystone maps, boss arenas), built from RePoE's PoE 2 WorldAreas export by renderer/scripts/build-poe2-areas.mjs; loader src/assets/data/poe2/areas.ts loads only in PoE 2. 1.0 swap (WOKEPOET-736) = rerun the script. Branch poe2-areas.
