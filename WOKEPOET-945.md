---
id: WOKEPOET-945
title: PoE 2 1.0 data run
status: In Progress
priority: High
effort: M
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: Agent
parentId: WOKEPOET-661
history:
  - type: activity
    user: Agent
    date: '2026-12-10T07:00:23.991Z'
    comment: Created ticket.
    id: a-2026-12-10t07-00-23-991z
  - type: activity
    user: Agent
    date: '2026-12-10T07:00:23.991Z'
    comment: Created as subtask of WOKEPOET-661.
    id: a-2026-12-10t07-00-23-991z
  - type: activity
    user: Agent
    date: '2026-12-10T07:17:07.657Z'
    comment: >-
      Preparation merged in PR 1454: 0.5.5.10's base names saved, filter names
      step tried on the real files. 1.330.29 is published, so players on it get
      the 1.0 data by download. The run starts 11 December 18:00 AEDT.
    id: a-2026-12-10t07-17-07-657z
  - type: activity
    user: Agent
    date: '2026-12-11T03:32:38.292Z'
    comment: >-
      GGG released the 1.0 tree export and item filter notes (news/1420). Draft
      PR https://github.com/guybnd/woke-poe-trade/pull/1455: tree build reads
      the new export layout, GGG's renames/removals/new items checked in the
      filter names step. Merges with the data run.
    id: a-2026-12-11t03-32-38-292z
---
Guy's pick (readiness page, question 3, A): start on 11 December 18:00 AEDT, follow renderer/scripts/poe2-launch-day.md, fix what breaks, merge once checks pass. Branch poe2-launch-data.

Before the patch: save scripts/poe2-base-ids.json from 0.5.5, which renames are found against. Keep filter-names.json empty until the 1.0 run: a 0.5 list would drop 1.0's new classes from an updated NeverSink filter.
