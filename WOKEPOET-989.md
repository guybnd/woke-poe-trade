---
id: WOKEPOET-989
title: >-
  Loot filter: levelling flasks get the flasks' raindrop map icon, not the gear
  hexagon
status: In Progress
priority: None
effort: XS
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-14T04:27:23.298Z'
    comment: Created ticket.
    id: a-2026-12-14t04-27-23-298z
  - type: comment
    user: Agent
    comment: >-
      Pick page: https://claude.ai/artifact/BqDkoo6vyC91SFUsM3xuk1 (icon A/B/C,
      sound keep/off). A built.
    date: '2026-12-14T04:28:56.110Z'
    selfAttested: true
    id: c-2026-12-14t04-28-56-110z
  - type: activity
    user: Agent
    date: '2026-12-14T04:29:51.347Z'
    comment: Updated implementation link.
    id: a-2026-12-14t04-29-51-347z
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1550'
---
Guy (14 Dec, PoE 2 campaign screenshot): the newest flask size showed a white hexagon on the minimap — loud and reads as gear. Cause: levelling-gear.ts flaskBlocks uses gearActions(3), whose icon is 2 White Hexagon (both games; PoE 1 Quicksilver too). Fix: small pink raindrop (flasks' own icon on Classic, same as Gear tab flasks). Branch flask-minimap-icons.
