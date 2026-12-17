---
id: WOKEPOET-1015
title: >-
  Price window: blank when PoE-mode code fails to load (retry, fall back to
  Rows, log)
status: Released
priority: None
effort: S
assignee: unassigned
tags:
  - bug
  - price-check
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-15T10:05:03.841Z'
    comment: Created ticket.
    id: a-2026-12-15t10-05-03-841z
  - type: activity
    user: Agent
    date: '2026-12-15T10:24:02.771Z'
    comment: Updated implementation link.
    id: a-2026-12-15t10-24-02-771z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1594 (64b3c69212). A failed Tooltip lines chunk load now
      shows Rows, logs a [ui] line, and retries (2/10/30 s, plus on the next
      check). Fake-game spec blocks the chunk: it fails on master in PoE 1 and
      PoE 2 and passes on the fix.
    date: '2026-12-15T10:24:04.302Z'
    completionComment: true
    id: c-2026-12-15t10-24-04-302z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-15T10:24:04.302Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-15T10:24:25.076Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:19.437Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1594'
needsAction: null
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
> **TL;DR:** If the Tooltip-lines (poe-kit) chunk fails to load, CheckedItem's `v-if="show && (!poeMode || poeOn)"` stays false forever and the price window is an empty title bar. Seen on the dev copy after a restart (2026-12-15). Fix: retry the import, draw Rows meanwhile, log the failure.
