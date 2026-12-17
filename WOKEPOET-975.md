---
id: WOKEPOET-975
title: 'PoE 2 gem tips: show Gemling Advanced Thaumaturgy quality effect'
status: Released
priority: Medium
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-13T03:35:47.230Z'
    comment: Created ticket.
    id: a-2026-12-13t03-35-47-230z
  - type: activity
    user: Agent
    date: '2026-12-13T03:56:11.393Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1519 open, review fixes
      in, waiting on CI.
    id: a-2026-12-13t03-56-11-393z
  - type: activity
    user: Agent
    date: '2026-12-13T04:06:02.446Z'
    comment: Updated implementation link.
    id: a-2026-12-13t04-06-02-446z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1519: PoE 2 gem tooltips show the Gemling Advanced
      Thaumaturgy quality line (game files GrantedEffectQualityStats.AltStats),
      312 gems.
    date: '2026-12-13T04:06:07.712Z'
    completionComment: true
    id: c-2026-12-13t04-06-07-712z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-13T04:06:07.712Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-13T04:06:09.980Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:45:03.199Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1519'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-17T15:45:01.273Z'
releaseDocPath: release-notes/0000
---
Guy (13 Dec): PoE 2 gem tooltips only show the normal "Additional Effects From 20% Quality" line; the Gemling Legionnaire's Advanced Thaumaturgy adds each skill's second quality effect (game table GrantedEffectQualityStats.AltStats). Show it too. Branch gemling-alt-quality.
