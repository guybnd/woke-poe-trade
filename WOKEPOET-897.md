---
id: WOKEPOET-897
title: PoE 2 items and stats from the game's own files (no RePoE)
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-890
history:
  - type: activity
    user: Agent
    date: '2026-12-03T00:56:32.024Z'
    comment: Created ticket.
    id: a-2026-12-03t00-56-32-024z
  - type: activity
    user: Agent
    date: '2026-12-03T00:56:32.024Z'
    comment: Created as subtask of WOKEPOET-890.
    id: a-2026-12-03t00-56-32-024z
  - type: activity
    user: Agent
    date: '2026-12-03T01:04:25.154Z'
    comment: Updated implementation link.
    id: a-2026-12-03t01-04-25-154z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1403: the PoE 2 data build reads the game's files by
      default, with --repoe as a fallback. Items are identical to the RePoE
      build; stats differ by one gem-quality wording.
    date: '2026-12-03T01:04:27.575Z'
    completionComment: true
    id: c-2026-12-03t01-04-27-575z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-03T01:04:27.575Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T01:04:27.978Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.455Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1403'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Guy's goal: as little third-party data as possible day to day. refresh-poe2-data.mjs now reads stat descriptions, bases, item classes, runes and mods from the game (scripts/game-data/poe2-sources.mjs); --repoe kept as a launch-day fallback. Proof on 0.5.5.10: items identical to the RePoE build, stats differ by one gem_quality wording. PR https://github.com/guybnd/woke-poe-trade/pull/1403. Next: PoE 2 areas (RePoE world_areas), poe2wiki pieces, ru/ko/zh languages.
