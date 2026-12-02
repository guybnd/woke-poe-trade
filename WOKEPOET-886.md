---
id: WOKEPOET-886
title: Game-data extractor + PoE 1 bench and Harvest data from game files
status: In Progress
priority: None
effort: L
assignee: unassigned
tags:
  - data
createdBy: Agent
updatedBy: Agent
parentId: WOKEPOET-880
history:
  - type: activity
    user: Agent
    date: '2026-12-02T12:24:39.736Z'
    comment: Created as subtask of WOKEPOET-880.
---
Owner: thread "Audit licences and plan dropping the fork".

Add a game-data extractor (SnosMe's pathofexile-dat, MIT, reading the GGG patch CDN). Build PoE 1 crafting bench and Harvest data from the game files, replacing the poedb craft-data scrape.

Spike notes:
- CDN exports take seconds for both games. PoE 1 version from poe-tool-dev latest.txt; PoE 2 version from repoe-fork poe2/version.txt.
- PoE 1 RecipeUnlockDisplay and HarvestCraftOptions are present.
- Nothing places Temple mods or the old Delve mods.
