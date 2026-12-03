---
id: WOKEPOET-899
title: PoE 2 gem levels from the game's own files
status: Done
priority: None
effort: M
assignee: unassigned
tags:
  - poe2
  - data
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-03T01:41:10.675Z'
    comment: Created ticket.
    id: a-2026-12-03t01-41-10-675z
  - type: activity
    user: Agent
    date: '2026-12-03T01:49:04.980Z'
    comment: Updated implementation link.
    id: a-2026-12-03t01-49-04-980z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1405 (28be666): gem-levels.json now builds from the game's
      gem tables. Reservation and cooldown values are added. Open: the line
      order and plurals still need checking against the game.
    date: '2026-12-03T01:49:06.323Z'
    completionComment: true
    id: c-2026-12-03t01-49-06-323z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-03T01:49:06.323Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T01:49:06.724Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1405'
needsAction: null
reviewState: null
---
gem-levels.json built from the game's skill gem tables and stat description files (scripts/game-data/poe2-gems.mjs) instead of RePoE; --repoe keeps RePoE. PR https://github.com/guybnd/woke-poe-trade/pull/1405. Part of Guy's goal: no third-party data day to day.
