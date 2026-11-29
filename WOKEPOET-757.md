---
id: WOKEPOET-757
title: 'Alt+F card: size cut ignored, Can be says Decent while filter hides'
status: In Progress
priority: Medium
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-29T11:59:51.600Z'
    comment: Created ticket.
    id: a-2026-11-29t11-59-51-600z
  - type: activity
    user: Agent
    date: '2026-11-29T12:03:20.379Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1164 open; review
      findings fixed; waiting on CI.
    id: a-2026-11-29t12-03-20-379z
---
Flesh and Spirit Ironscale Gauntlets ~5c avg: Can be says 5c Decent, card says Hidden. Filter is right: Strict+ size cut makes a 2x2 count 75% (3.75c → Normal), and Uniques has Small and Normal off. Card's Can be rows and needle used unscaled settings (no sizeOn). Fix: card uses scaled settings for the cut, Can be steps use it, a Size cut line says why, hover names the page that turns steps off.
