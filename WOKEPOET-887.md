---
id: WOKEPOET-887
title: PoE 2 mod tiers from the game files
status: Todo
priority: None
effort: L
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
    date: '2026-12-02T12:24:42.292Z'
    comment: Created as subtask of WOKEPOET-880.
---
Owner: thread "Audit licences and plan dropping the fork".

Build data/poe2/mod-tiers.json from the game files instead of poe2db:
- a stat_descriptions.csd parser for wording;
- placement from spawn tags;
- essences from EssenceMods.

Keep poe2db for spawn weights only, because GGG ships PoE 2 spawn weights empty.

Spike notes: CDN exports take seconds; the PoE 2 version comes from repoe-fork poe2/version.txt.
