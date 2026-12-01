---
id: WOKEPOET-845
title: 'Gear page slow: every click freezes the editor'
status: In Progress
priority: High
effort: None
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-01T04:44:16.342Z'
    comment: Created ticket.
    id: a-2026-12-01t04-44-16-342z
  - type: activity
    user: Agent
    date: '2026-12-01T04:49:40.245Z'
    comment: Updated implementation link.
    id: a-2026-12-01t04-49-40-245z
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1327'
---
Guy 2026-12-01: the filter editor's Gear page is really slow.

Profiled over CDP: one Gear click = one full filter rebuild (~0.7 s at normal priority, much more at Idle behind PoE) + page update (~0.5 s). Over half of the rebuild was recompiling the Loot tab's rules, which a Gear edit doesn't change; the page also matched every test drop against the filter twice per click.

Fix (branch gear-perf): reuse unchanged Loot tab compiles (main, gems, gold) by an input hash with per-call copies; keep idGroups between rebuilds; drops preview matches only the side shown and the drop in focus. Test filter-compile-kept.test.ts.
