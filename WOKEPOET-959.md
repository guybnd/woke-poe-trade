---
id: WOKEPOET-959
title: 'PoE 2 Ctrl+Space: affix rows open to every tier'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-12T04:36:47.898Z'
    comment: Created ticket.
    id: a-2026-12-12t04-36-47-898z
  - type: activity
    user: Agent
    date: '2026-12-12T04:36:49.954Z'
    comment: Updated implementation link.
    id: a-2026-12-12t04-36-49-954z
  - type: comment
    user: Agent
    comment: >-
      PR 1497 merged: affix rows open to every tier in PoE 2 Ctrl+Space; shared
      tier list. Delivered page
      https://claude.ai/artifact/TRAGeGZ6Y7aVfnsUf7GALF
    date: '2026-12-12T04:36:51.111Z'
    completionComment: true
    id: c-2026-12-12t04-36-51-111z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-12T04:36:51.111Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-12T04:36:52.932Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:45:08.690Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1497'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-17T15:45:01.273Z'
releaseDocPath: release-notes/0000
---
Guy (12 Dec): "where we show affixes we should allow dropdown to see tiers". Shipped in PR 1497: base Prefixes/Suffixes rows open to tier, values, ilvl, weight from data/poe2/mod-tiers.json (1.0.0.2 game files); shared TierLadder.vue with the price check mod tooltip.
