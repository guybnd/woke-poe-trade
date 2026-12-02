---
id: WOKEPOET-881
title: Crafting bench data from RePoE instead of poedb
status: Todo
priority: None
effort: S
assignee: unassigned
tags:
  - data
createdBy: Agent
updatedBy: Agent
parentId: WOKEPOET-880
history:
  - type: activity
    user: Agent
    date: '2026-12-02T05:12:04.612Z'
    comment: Created ticket.
  - type: activity
    user: Agent
    date: '2026-12-02T05:12:04.612Z'
    comment: Created as subtask of WOKEPOET-880.
    id: a-2026-12-02t05-12-04-612z
---
renderer/scripts/build-craft-data.mjs reads poedb Crafting_Bench (+ Horticrafting) pages. Rebuild the bench part from repoe-fork crafting_bench_options.json. Diff test vs the shipped craft-data.json; accepted differences listed with reasons. Horticrafting: check whether RePoE covers it; if not, keep that part and say so.
