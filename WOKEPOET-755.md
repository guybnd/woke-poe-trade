---
id: WOKEPOET-755
title: One shared map runs tracker (Runs showed 0 maps with Session story off)
status: In Progress
priority: High
effort: L
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: claude-code@guy-pc
history:
  - type: activity
    user: Agent
    date: '2026-11-29T11:55:41.446Z'
    comment: Created ticket.
    id: a-2026-11-29t11-55-41-446z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-11-29T11:55:52.289Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-11-29t11-55-52-289z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-11-29T11:55:52.289Z'
needsAction: null
claim:
  holder: claude-code@guy-pc
  claimedAt: '2026-11-29T11:55:52.289Z'
  expiresAt: '2026-11-29T12:25:52.289Z'
---
A user (standalone, not admin, Client.txt right) saw every Net worth run at 0 maps. Runs read map counts only from Session story's map-history files, which only Session story's widget writes.

Build: one headless map tracker in shared code (one parser, one same-map rule), running whenever the game log is read, saving map-history. Session story, Net worth, Runs, Drop counter and Death recap read from it. Guy said build 2026-11-29.
