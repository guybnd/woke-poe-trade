---
id: WOKEPOET-886
title: Game-data extractor + PoE 1 bench and Harvest data from game files
status: Released
priority: None
effort: L
assignee: unassigned
tags:
  - data
createdBy: Agent
updatedBy: You
parentId: WOKEPOET-880
history:
  - type: activity
    user: Agent
    date: '2026-12-02T12:24:39.736Z'
    comment: Created ticket.
    id: a-2026-12-02t12-24-39-736z
  - type: activity
    user: Agent
    date: '2026-12-02T12:24:39.736Z'
    comment: Created as subtask of WOKEPOET-880.
    id: a-2026-12-02t12-24-39-736z
  - type: activity
    user: Agent
    date: '2026-12-02T12:45:55.899Z'
    comment: Updated implementation link.
    id: a-2026-12-02t12-45-55-899z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1385 (merged ed51a41): scripts/game-data reads the game's
      tables from GGG's patch servers; crafting bench + Harvest built from them
      (766/789 crafts identical, 17 disabled map device crafts gone, 6 in game
      wording, Harvest identical, no mod-tip match lost).
    date: '2026-12-02T12:45:57.548Z'
    completionComment: true
    id: c-2026-12-02t12-45-57-548z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-02T12:45:57.548Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-02T12:45:58.091Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.639Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1385'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Owner: thread "Audit licences and plan dropping the fork".

Add a game-data extractor (SnosMe's pathofexile-dat, MIT, reading the GGG patch CDN). Build PoE 1 crafting bench and Harvest data from the game files, replacing the poedb craft-data scrape.

Spike notes:
- CDN exports take seconds for both games. PoE 1 version from poe-tool-dev latest.txt; PoE 2 version from repoe-fork poe2/version.txt.
- PoE 1 RecipeUnlockDisplay and HarvestCraftOptions are present.
- Nothing places Temple mods or the old Delve mods.
