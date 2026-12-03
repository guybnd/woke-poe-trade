---
id: WOKEPOET-923
title: >-
  Loot filter: cluster enchant rows never match (EnchantmentPassiveNode got the
  grant text)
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
    date: '2026-12-03T04:35:07.183Z'
    comment: Created ticket.
---
item-facts stored "12% increased Lightning Damage" as the cluster passive node; filter rows test the game's name "Lightning Damage", so Alt+F card / Preview showed the band row (e.g. 12-passive ilvl 84 Lightning Large at ~5c instead of the 171c row). Fix: game-file table (PassiveTreeExpansionSkills → PassiveSkills.Name + worded stats) mapping grant lines → node names. Branch cluster-enchant-match.
