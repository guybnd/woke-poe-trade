---
id: WOKEPOET-1015
title: >-
  Price window: blank when PoE-mode code fails to load (retry, fall back to
  Rows, log)
status: In Progress
priority: None
effort: S
assignee: unassigned
tags:
  - bug
  - price-check
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-15T10:05:03.841Z'
    comment: Created ticket.
---
> **TL;DR:** If the Tooltip-lines (poe-kit) chunk fails to load, CheckedItem's `v-if="show && (!poeMode || poeOn)"` stays false forever and the price window is an empty title bar. Seen on the dev copy after a restart (2026-12-15). Fix: retry the import, draw Rows meanwhile, log the failure.
