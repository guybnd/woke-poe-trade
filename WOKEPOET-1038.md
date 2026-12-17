---
id: WOKEPOET-1038
title: >-
  Price check: Remove from item; picked rows' slider always on show; opaque PoE
  2 tooltips
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - price-check
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-16T17:31:35.515Z'
    comment: Created ticket.
    id: a-2026-12-16t17-31-35-515z
  - type: activity
    user: Agent
    date: '2026-12-16T17:31:37.596Z'
    comment: Updated implementation link.
    id: a-2026-12-16t17-31-37-596z
  - type: comment
    user: Agent
    comment: >-
      Merged as squash 70ed14011b, CI green. Tested in both games (remove-mod
      unit tests for PoE 1 and PoE 2, tidy spec for both).
    date: '2026-12-16T17:31:38.696Z'
    completionComment: true
    id: c-2026-12-16t17-31-38-696z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-16T17:31:38.696Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:02.191Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1646'
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR** Right-click a mod › Remove from item searches its slot as empty; a picked row's slider line is always shown (no hover reveal); PoE 2 item tooltips are 97% opaque.

Guy's calls on 2026-12-17, after trying them in the dev build. Shipped in PR https://github.com/guybnd/woke-poe-trade/pull/1646.
