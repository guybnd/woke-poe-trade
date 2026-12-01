---
id: WOKEPOET-847
title: 'Price check: roll ranges on rare and magic mod lines'
status: Require Input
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
---
Guy asked where mod ranges went on price check lines. Finding: they were never removed. Inline Alt-style ranges were built for uniques only (PR 684, pick C, WOKEPOET-420). Rares lost visible ranges on unpicked lines when Tooltip lines became the default layout (PR 290); picked rows still show the min/max slider, and hover shows the tier table (PR 918).

Pick page: https://claude.ai/artifact/J6EtiN2rPV8q5uMPoRKUCF (A = range after every rolling number, recommended; switch A = none).
