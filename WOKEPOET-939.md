---
id: WOKEPOET-939
title: Soul core imbue calculator (price check chip + ranking tool)
status: Done
priority: Medium
effort: None
assignee: unassigned
tags:
  - price-check
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-05T02:20:51.283Z'
    comment: Created ticket.
    id: a-2026-12-05t02-20-51-283z
  - type: activity
    user: Agent
    date: '2026-12-05T04:16:25.841Z'
    comment: Updated implementation link.
    id: a-2026-12-05t04-16-25-841z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1443: an Imbue chip on clean 20/20 skill gems (price check
      window and quick card), and a Soul cores tool that ranks skill gems by
      average profit per core with profit chance (picks C, O2, H3). PoE 1 only,
      hidden in PoE 2. Delivered page:
      https://claude.ai/artifact/NuA6snGk9GGShX91y7DfgB
    date: '2026-12-05T04:16:31.246Z'
    completionComment: true
    id: c-2026-12-05t04-16-31-246z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-05T04:16:31.246Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-05T04:16:36.574Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1443'
needsAction: null
reviewState: null
---
PoE 1 only. Which supports a Soul Core can imbue on each skill (from the game files: link rules, colours, 12 bad outcomes), odds (community estimate, not in client), poe.ninja ImbuedGem prices. Picks page: https://claude.ai/artifact/8XBcWnxpqFcXsVz7YqctWX . Branch feat/soul-core-imbue (wt\soul-core-imbue). Data: renderer/scripts/build-soul-cores.mjs -> public/data/en/soul-cores.json.
