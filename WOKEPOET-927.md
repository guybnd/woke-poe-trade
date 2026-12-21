---
id: WOKEPOET-927
title: 'Hover cards: game-look frame; chart hovers in the app card'
status: Released
priority: Medium
effort: S
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: You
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
  - type: activity
    user: Agent
    date: '2026-12-03T13:25:25.688Z'
    comment: Updated implementation link.
    id: a-2026-12-03t13-25-25-688z
  - type: comment
    user: Agent
    comment: >-
      PR 1426 merged (756e218076): Net worth's today/per-hour hovers are in the
      help card (lead + bullets, bold terms, follow their text, close on
      press/removal); chart SVG titles use the app card, also over Market rows'
      item tooltip; hover cards framed in the game look. Startup JS unchanged.
      Tested PoE 1 + PoE 2 (title-tip, chart-patch-marks), Net worth PoE 1 only.
    date: '2026-12-03T13:25:27.800Z'
    completionComment: true
    id: c-2026-12-03t13-25-27-800z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-03T13:25:27.800Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-03T13:25:28.199Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.085Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1426'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Guy (summary page comment, Dec 3) on Net worth's inflation hover: "what is this ugly ass tooltip it doesnt fit our protocol".

- Title hover card and WInfo card wear the panels' bronze frame + lit corners in the game look (--w-tip-line/--w-tip-shadow).
- SVG <title> hovers (patch marks, last-league line, chart points) showed the browser's grey box; title-tip.ts now shows them in the app card.
- Both games checked (title card, patch mark hover). Branch std-tooltips.
