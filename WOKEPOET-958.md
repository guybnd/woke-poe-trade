---
id: WOKEPOET-958
title: 'PoE 2: Forgemarks (Crimson Leather) missing currency view'
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-12T03:39:24.814Z'
    comment: Created ticket.
    id: a-2026-12-12t03-39-24-814z
  - type: activity
    user: Agent
    date: '2026-12-13T03:49:02.815Z'
    comment: Updated implementation link.
    id: a-2026-12-13t03-49-02-815z
  - type: comment
    user: Agent
    comment: >-
      Download fix landed with #1502 (exchange groups). PR 1493 merged:
      Forgemarks & Bloodmarks related family + Crimson Leather price check guard
      test (PoE 1 + PoE 2).
    date: '2026-12-13T03:49:04.044Z'
    completionComment: true
    id: c-2026-12-13t03-49-04-044z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-13T03:49:04.044Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-13T03:49:04.565Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:45:03.481Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1493'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-17T15:45:01.273Z'
releaseDocPath: release-notes/0000
---
Price check of Crimson Leather in PoE 2 1.0 showed only the bulk list. Cause: poe.ninja files 1.0's Forgemarks & Bloodmarks in a new exchange category (Forgemarks) that background/poe2/ninja.ts never fetched. Fix: add it, learn new categories from poe.ninja's search list, Market entry, related family. Branch poe2-new-currency.
