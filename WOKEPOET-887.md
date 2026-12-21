---
id: WOKEPOET-887
title: PoE 2 mod tiers from the game files
status: Released
priority: None
effort: L
assignee: unassigned
tags:
  - data
  - poe2
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-880
history:
  - type: activity
    user: Agent
    date: '2026-12-02T12:24:42.292Z'
    comment: Created ticket.
    id: a-2026-12-02t12-24-42-292z
  - type: activity
    user: Agent
    date: '2026-12-02T12:24:42.292Z'
    comment: Created as subtask of WOKEPOET-880.
    id: a-2026-12-02t12-24-42-292z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-02T16:36:37.801Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-02t16-36-37-801z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-02T16:36:37.801Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-02T17:07:54.199Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-02t17-07-54-199z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-02T17:07:54.202Z'
  - type: activity
    user: Agent
    date: '2026-12-02T17:37:44.285Z'
    comment: Updated implementation link.
    id: a-2026-12-02t17-37-44-285z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1398 (merged 67af6d0): PoE 2 mod-tiers.json now built from
      game files 0.5.5.10 (Mods/stat_descriptions/EssenceMods/spawn tags),
      poe2db for spawn weights only. 0 tier/wording/weight changes on shared
      rows; mana flasks lose the minion life ladder (game puts it on life flasks
      only); new Cannons and Bucklers_str_dex kinds; 6 desecrated rows use game
      wording. Open: Lightless bleed line order and Trarthan Cannon rare drop
      not checked in game.
    date: '2026-12-02T17:37:51.677Z'
    completionComment: true
    id: c-2026-12-02t17-37-51-677z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-02T17:37:51.677Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-02T17:37:53.237Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.509Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1398'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Owner: thread "Audit licences and plan dropping the fork".

Build data/poe2/mod-tiers.json from the game files instead of poe2db:
- a stat_descriptions.csd parser for wording;
- placement from spawn tags;
- essences from EssenceMods.

Keep poe2db for spawn weights only, because GGG ships PoE 2 spawn weights empty.

Spike notes: CDN exports take seconds; the PoE 2 version comes from repoe-fork poe2/version.txt.
