---
id: WOKEPOET-897
title: PoE 2 items and stats from the game's own files (no RePoE)
status: In Progress
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Agent
parentId: WOKEPOET-890
history:
  - type: activity
    user: Agent
    date: '2026-12-03T00:56:32.024Z'
    comment: Created as subtask of WOKEPOET-890.
---
Guy's goal: as little third-party data as possible day to day. refresh-poe2-data.mjs now reads stat descriptions, bases, item classes, runes and mods from the game (scripts/game-data/poe2-sources.mjs); --repoe kept as a launch-day fallback. Proof on 0.5.5.10: items identical to the RePoE build, stats differ by one gem_quality wording. PR https://github.com/guybnd/woke-poe-trade/pull/1403. Next: PoE 2 areas (RePoE world_areas), poe2wiki pieces, ru/ko/zh languages.
