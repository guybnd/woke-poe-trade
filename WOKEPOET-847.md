---
id: WOKEPOET-847
title: 'Price check: tier table opens at once on the tier label'
status: In Progress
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
    date: '2026-12-01T06:18:53.329Z'
    comment: Created ticket.
    id: a-2026-12-01t06-18-53-329z
  - type: activity
    user: Agent
    date: '2026-12-01T06:31:29.910Z'
    comment: Updated title. Updated implementation link.
    id: a-2026-12-01t06-31-29-910z
  - type: status_change
    from: Require Input
    to: In Progress
    user: Agent
    date: '2026-12-01T06:31:34.161Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1332'
needsAction: null
---
Guy asked where mod ranges went on price check lines. Finding: they were never removed. Inline Alt-style ranges were built for uniques only (PR 684, pick C, WOKEPOET-420). Rares lost visible ranges on unpicked lines when Tooltip lines became the default layout (PR 290); picked rows still show the min/max slider, and hover shows the tier table (PR 918).

Pick page: https://claude.ai/artifact/J6EtiN2rPV8q5uMPoRKUCF (A = range after every rolling number, recommended; switch A = none).
