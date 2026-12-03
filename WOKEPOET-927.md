---
id: WOKEPOET-927
title: 'Hover cards: game-look frame; chart hovers in the app card'
status: In Progress
priority: Medium
effort: S
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-03T12:07:22.333Z'
    comment: Created ticket.
    id: a-2026-12-03t12-07-22-333z
  - type: activity
    user: Agent
    date: '2026-12-03T12:14:40.718Z'
    comment: Updated implementation link.
    id: a-2026-12-03t12-14-40-718z
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1426'
---
Guy (summary page comment, Dec 3) on Net worth's inflation hover: "what is this ugly ass tooltip it doesnt fit our protocol".

- Title hover card and WInfo card wear the panels' bronze frame + lit corners in the game look (--w-tip-line/--w-tip-shadow).
- SVG <title> hovers (patch marks, last-league line, chart points) showed the browser's grey box; title-tip.ts now shows them in the app card.
- Both games checked (title card, patch mark hover). Branch std-tooltips.
