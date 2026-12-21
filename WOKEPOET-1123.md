---
id: WOKEPOET-1123
title: 'PoE 2: Prism of Belief on post-1.0 skills reads as "No mods" (stale stat data)'
status: Released
priority: High
effort: S
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-20T02:05:56.272Z'
    comment: Created ticket.
    id: a-2026-12-20t02-05-56-272z
  - type: activity
    user: Agent
    date: '2026-12-20T02:05:59.624Z'
    comment: Updated implementation link.
    id: a-2026-12-20t02-05-59-624z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1751, merged as e700b6193. The PoE 2 data is rebuilt from
      game files 1.0.0.5.3 and the trade site's Dec 20 lists. The skill-level
      line now has 302 skills, the Runeforged Array Buckler base is in, and the
      saved trade2 lists are refreshed. A new Prism of Belief test fails on
      master and passes on the branch. Data version 102. PoE 1 data is unchanged
      and the full CI passed.
    date: '2026-12-20T02:06:01.585Z'
    completionComment: true
    id: c-2026-12-20t02-06-01-585z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-20T02:06:01.585Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-20T02:06:04.674Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.160Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1751'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** PoE 2 skill-level mods for skills added since 1.0 (Shadow Extraction, Blade Vortex, traps…) weren't recognised because stats.ndjson predated the trade site's list. Rebuilt the PoE 2 data; fixed in PR 1751.

Guy's report: a Prism of Belief with "+3 to Level of all Shadow Extraction Skills" showed "Not recognized modifier". 56 of 298 trade skills were missing from "# to Level of all # Skills".
