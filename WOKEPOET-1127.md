---
id: WOKEPOET-1127
title: Auto update installs without closing PoE or the app
status: In Progress
priority: High
effort: None
assignee: unassigned
tags:
  - updates
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-20T04:06:16.647Z'
    comment: Created ticket.
---
A player with auto update on said the new version never installs unless they close PoE or the app. Cause: a downloaded update installed only once PoE had been closed 3 minutes, or on quit.

Fix (branch auto-update-install): install right away when the app opens and the update is ready before the overlay is used; opt-in "Restart to update while playing" installs once the overlay sat unused 3 minutes; never mid price check; a self-install that didn't take isn't retried every start.
