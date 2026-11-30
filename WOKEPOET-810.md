---
id: WOKEPOET-810
title: 'Strictness slider: stay open, hold until Save + reload / Discard'
status: In Progress
priority: High
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-30T16:44:02.904Z'
    comment: Created ticket.
---
Guy: moving Strictness saved + reloaded the filter at once and closed the window. Cause: the editor's StrictnessSlider called store.setLevel, which saves and sends /itemfilter (PoE takes focus, overlay hides). Fix: slider loads the level without saving; Unsaved bar lists "Strictness: A → B"; Save + reload or Discard. Branch strict-slider-hold.
