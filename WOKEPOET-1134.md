---
id: WOKEPOET-1134
title: 'Icon row: messages stop shifting icons (shelf / Campaign plate redesign)'
status: Require Input
priority: None
effort: None
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-21T02:28:21.166Z'
    comment: Created ticket.
---
> **TL;DR:** Dock messages (trade offers, Campaign Next:, peeks) widen their plate and shove every icon after them; Campaign pins make a ragged two-line plate. Pick page with 3 questions: where messages go, Campaign plate layout, several at once.

Pick page: https://claude.ai/artifact/E4fyYuVBKCgVQR1K6sD4S5 (slug 69ca0d97-2bab-497f-8b8f-2f8a81b4f6ba, collection `choice`: where / camp / many / general).
Code: dock/DockIcon.vue (peek + readouts inline in the plate), campaign/pins.ts (hint below line), dock/Dock.vue.
