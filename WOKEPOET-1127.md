---
id: WOKEPOET-1127
title: Auto update installs without closing PoE or the app
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - updates
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-20T04:06:16.647Z'
    comment: Created ticket.
    id: a-2026-12-20t04-06-16-647z
  - type: activity
    user: Agent
    date: '2026-12-20T04:28:50.508Z'
    comment: Updated implementation link.
    id: a-2026-12-20t04-28-50-508z
  - type: comment
    user: Agent
    comment: >-
      PR 1764 merged: updates install on opening the app (before the overlay is
      used), opt-in Restart to update while playing (3 min unused), failed
      self-installs not retried.
    date: '2026-12-20T04:28:51.426Z'
    completionComment: true
    id: c-2026-12-20t04-28-51-426z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-20T04:28:51.426Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-20T04:28:53.123Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.059Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1764'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
A player with auto update on said the new version never installs unless they close PoE or the app. Cause: a downloaded update installed only once PoE had been closed 3 minutes, or on quit.

Fix (branch auto-update-install): install right away when the app opens and the update is ready before the overlay is used; opt-in "Restart to update while playing" installs once the overlay sat unused 3 minutes; never mid price check; a self-install that didn't take isn't retried every start.
