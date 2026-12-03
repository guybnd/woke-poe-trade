---
id: WOKEPOET-925
title: 'Patch labels: keep them off the price line on the League chart'
status: In Progress
priority: None
effort: None
assignee: unassigned
tags:
  - price-check
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-03T05:40:02.411Z'
    comment: Created ticket.
---
> **TL;DR:** Patch mark labels (e.g. "3.30.0c") can sit right on the price line's peak (The Doctor, around 15 Nov). Move the labels to the chart's top edge, or to whichever side the line isn't on, and keep the dashed mark.

Follow-up to WOKEPOET-903 (PR 1411), reported by the dev build owner 2026-12-03. Both games. Needs a fake-game check that labels don't overlap the line.
