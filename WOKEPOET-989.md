---
id: WOKEPOET-989
title: >-
  Loot filter: levelling flasks get the flasks' raindrop map icon, not the gear
  hexagon
status: Released
priority: None
effort: XS
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Guy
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
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1550: levelling flask rules (newest life/mana size, PoE 1
      Quicksilver) use MinimapIcon 2 Pink Raindrop instead of the gear's 2 White
      Hexagon. Tests in both games. Pick page still open for icon/sound picks.
    date: '2026-12-14T04:34:44.416Z'
    completionComment: true
    id: c-2026-12-14t04-34-44-416z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-14T04:34:44.416Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-14T04:34:46.488Z'
  - type: comment
    user: Agent
    comment: >-
      Guy's picks (icon B grey raindrop, sound B none) merged in
      https://github.com/guybnd/woke-poe-trade/pull/1552.
    date: '2026-12-14T04:47:45.291Z'
    selfAttested: true
    id: c-2026-12-14t04-47-45-291z
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:29.789Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1550'
needsAction: null
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
Guy (14 Dec, PoE 2 campaign screenshot): the newest flask size showed a white hexagon on the minimap — loud and reads as gear. Cause: levelling-gear.ts flaskBlocks uses gearActions(3), whose icon is 2 White Hexagon (both games; PoE 1 Quicksilver too). Fix: small pink raindrop (flasks' own icon on Classic, same as Gear tab flasks). Branch flask-minimap-icons.
