---
id: WOKEPOET-983
title: 'Bug hunt 13 Dec: whole app, weight on today''s PoE 2 PRs'
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-13T09:59:47.988Z'
    comment: Created ticket.
    id: a-2026-12-13t09-59-47-988z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-13T09:59:50.278Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-13t09-59-50-278z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-13T09:59:50.278Z'
  - type: activity
    user: Agent
    date: '2026-12-13T10:16:36.177Z'
    comment: >-
      Hunt done: 17 sure bugs (fixing, branch bug-hunt-1213), 8 picks
      https://claude.ai/artifact/4vz5BeKb1HhyZw726Up6Hr, list
      E:\Git\woke\scratch\hunt-1213\bug-list.md
    id: a-2026-12-13t10-16-36-177z
  - type: activity
    user: Event Horizon
    date: '2026-12-13T10:29:51.879Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-13t10-29-51-879z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-13T10:29:51.922Z'
  - type: activity
    user: Agent
    date: '2026-12-13T10:41:03.003Z'
    comment: Updated implementation link.
    id: a-2026-12-13t10-41-03-003z
  - type: comment
    user: Agent
    comment: >-
      PR 1530 merged: 17 bug fixes (price check, builds, loot filter, map check,
      sales, PoE 2 tree), each with a test failing on master. 8 design picks on
      https://claude.ai/artifact/4vz5BeKb1HhyZw726Up6Hr, built in a follow-up
      once chosen.
    date: '2026-12-13T10:41:04.840Z'
    completionComment: true
    id: c-2026-12-13t10-41-04-840z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-13T10:41:04.840Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-13T10:41:07.478Z'
  - type: activity
    user: Agent
    date: '2026-12-13T12:13:31.613Z'
    comment: >-
      Guy's 8 picks (all A): 7 built and merged in
      https://github.com/guybnd/woke-poe-trade/pull/1533; uncut badge line
      handed to the uncut gem thread.
    id: a-2026-12-13t12-13-31-613z
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:31.047Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1530'
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
Guy asked for a bug hunt (13 Dec). Six hunters: price check, parser/uniques, builds/gems/leveling, PoE 2 tree, loot filter, rest of app. Sure bugs in one batch PR (branch bug-hunt-1213), design questions on one pick page, then a release.
