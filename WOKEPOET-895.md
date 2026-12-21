---
id: WOKEPOET-895
title: 'Beast price check: hide unsearchable mods, show Blood Altar keep chance'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - price-check
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-02T16:09:14.977Z'
    comment: Created ticket.
    id: a-2026-12-02t16-09-14-977z
  - type: activity
    user: Agent
    date: '2026-12-02T16:21:56.150Z'
    comment: Updated implementation link.
    id: a-2026-12-02t16-21-56-150z
  - type: comment
    user: Agent
    comment: >-
      PR 1393 merged: captured beasts no longer show Not recognized modifier
      rows / Stats ignored / Add a mod; Blood Altar keep chance shown on the
      panel and as a green "N% keep" tag on listings; What's new line with demo.
    date: '2026-12-02T16:45:01.841Z'
    completionComment: true
    id: c-2026-12-02t16-45-01-841z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-02T16:45:01.841Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-02T16:45:02.299Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.556Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1393'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Guy (2026-12-03): beast mods show as untradeable in the price check; hide them if they really are; the "chance not to be consumed" mod should be visible.

Checked: the trade site has no filter for any beast mod (empty hashes on listings). The keep mod still exists in 3.30 (Two-Hearted Hunt notable, 10%/20%).

Building: no Stats ignored / Add a mod for captured beasts; keep chance line in the Blood Altar panel; "N% keep" tag on listings that have it. Branch beast-mods-hide-keep.
