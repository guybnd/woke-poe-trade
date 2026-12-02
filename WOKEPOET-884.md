---
id: WOKEPOET-884
title: Mod tiers from RePoE instead of poedb (PoE 1 and PoE 2)
status: Todo
priority: None
effort: M
assignee: unassigned
tags:
  - data
  - poe2
createdBy: Agent
updatedBy: Agent
parentId: WOKEPOET-880
history:
  - type: activity
    user: Agent
    date: '2026-12-02T05:12:11.717Z'
    comment: Created ticket.
  - type: activity
    user: Agent
    date: '2026-12-02T05:12:11.717Z'
    comment: Created as subtask of WOKEPOET-880.
    id: a-2026-12-02t05-12-11-717z
---
data/mod-tiers.json (900 KB, build-mod-tiers.mjs) and data/poe2/mod-tiers.json (build-poe2-mod-tiers.mjs) are scraped from poedb/poe2db. Rebuild from repoe-fork mods.json (PoE 1) and poe2 mods, deriving tier numbers by mod level within each group/base as poedb does. Diff test vs shipped files over every mod/base; tier labels on real items (PoE 1 and PoE 2 fixtures) must match; accepted differences listed with reasons. Keep the poedb scripts until the diff is clean.
