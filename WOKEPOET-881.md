---
id: WOKEPOET-881
title: Crafting bench data from RePoE instead of poedb
status: Archived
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
    id: a-2026-12-02t05-12-04-612z
  - type: activity
    user: Agent
    date: '2026-12-02T05:12:04.612Z'
    comment: Created as subtask of WOKEPOET-880.
    id: a-2026-12-02t05-12-04-612z
  - type: comment
    user: Agent
    comment: >-
      Won't do: RePoE lacks bench unlocks and Harvest crafts, so it can't
      replace the current source.
    date: '2026-12-02T09:04:37.999Z'
    id: c-2026-12-02t09-04-37-999z
  - type: status_change
    from: Todo
    to: Archived
    user: Agent
    date: '2026-12-02T09:04:37.999Z'
needsAction: null
---
renderer/scripts/build-craft-data.mjs reads poedb Crafting_Bench (+ Horticrafting) pages. Rebuild the bench part from repoe-fork crafting_bench_options.json. Diff test vs the shipped craft-data.json; accepted differences listed with reasons. Horticrafting: check whether RePoE covers it; if not, keep that part and say so.
