---
id: WOKEPOET-945
title: PoE 2 1.0 data run
status: Released
priority: High
effort: M
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: You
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
  - type: activity
    user: Agent
    date: '2026-12-11T07:02:55.030Z'
    comment: >-
      18:02: patch server and Steam install still 0.5.5.10; rechecking 18:47
      then spaced to launch. 1.330.30 (day-one prices) built as draft, waiting
      on Guy's publish yes; PRs 1456/1457/1458 merged.
    id: a-2026-12-11t07-02-55-030z
  - type: activity
    user: Agent
    date: '2026-12-11T09:51:09.662Z'
    comment: >-
      PR 1460 merged (f2c0928): PoE 2 game-file data from 1.0.0.1 (GROWN per
      game, domainOf, shield split, gem levels, tree from 1455). Left for after
      launch: items/stats/base-drops from the 1.0 trade site, then gem levels
      for new gems, route, ninja check, poe2db weights.
    id: a-2026-12-11t09-51-09-662z
  - type: activity
    user: Agent
    date: '2026-12-11T10:49:27.486Z'
    comment: >-
      PR 1462 merged: 434 new 1.0 bases/gems/currency from game files (tooltips,
      gem levels), 10 new bases with estimated ranks in our filter.
      https://github.com/guybnd/woke-poe-trade/pull/1462
    id: a-2026-12-11t10-49-27-486z
  - type: activity
    user: Agent
    date: '2026-12-11T16:23:59.006Z'
    comment: >-
      PR 1466 merged: data rebuilt on patch 1.0.0.2 with the updated dat-schema
      (91 gems' doubled numbers fixed, ignite/freeze/shock suffixes wand/staff
      only), gem level requirements in tooltips.
      https://github.com/guybnd/woke-poe-trade/pull/1466
    id: a-2026-12-11t16-23-59-006z
  - type: activity
    user: Agent
    date: '2026-12-11T19:40:13.649Z'
    comment: >-
      PR 1478 merged: PoE 2 data from the live 1.0 trade site (trade sync,
      items/stats, keep lines missing from the launch-day lists, empty exchange
      groups keep saved entries). poe.ninja 1.0 still empty; ninja check and
      in-game list next.
    id: a-2026-12-11t19-40-13-649z
  - type: comment
    user: Agent
    comment: >-
      Board cleanup (Guy approved 2026-12-22): merged in #1462, #1466, #1478;
      only a poe.ninja check remained.
    date: '2026-12-21T16:09:16.404Z'
    completionComment: true
    id: c-2026-12-21t16-09-16-404z
  - type: status_change
    from: In Progress
    to: Done
    user: Agent
    date: '2026-12-21T16:09:16.404Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:01.752Z'
needsAction: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Guy's pick (readiness page, question 3, A): start on 11 December 18:00 AEDT, follow renderer/scripts/poe2-launch-day.md, fix what breaks, merge once checks pass. Branch poe2-launch-data.

Before the patch: save scripts/poe2-base-ids.json from 0.5.5, which renames are found against. Keep filter-names.json empty until the 1.0 run: a 0.5 list would drop 1.0's new classes from an updated NeverSink filter.
