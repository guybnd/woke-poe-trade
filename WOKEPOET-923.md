---
id: WOKEPOET-923
title: >-
  Loot filter: cluster enchant rows never match (EnchantmentPassiveNode got the
  grant text)
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-03T04:35:07.183Z'
    comment: Created ticket.
    id: a-2026-12-03t04-35-07-183z
  - type: activity
    user: Agent
    date: '2026-12-03T04:56:31.748Z'
    comment: Updated implementation link.
    id: a-2026-12-03t04-56-31-748z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1420 (merged): cluster grant lines map to the game's
      EnchantmentPassiveNode names via a game-file table (cluster-nodes.ts);
      Alt+F card/Preview now land on enchant rows.
    date: '2026-12-03T04:56:33.162Z'
    completionComment: true
    id: c-2026-12-03t04-56-33-162z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-03T04:56:33.162Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T04:56:33.619Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.273Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1420'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
item-facts stored "12% increased Lightning Damage" as the cluster passive node; filter rows test the game's name "Lightning Damage", so Alt+F card / Preview showed the band row (e.g. 12-passive ilvl 84 Lightning Large at ~5c instead of the 171c row). Fix: game-file table (PassiveTreeExpansionSkills → PassiveSkills.Name + worded stats) mapping grant lines → node names. Branch cluster-enchant-match.
