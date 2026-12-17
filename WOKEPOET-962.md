---
id: WOKEPOET-962
title: 'PoE 2 Market: every category and item, priced or not'
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - feature
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-12T06:17:47.151Z'
    comment: Created ticket.
    id: a-2026-12-12t06-17-47-151z
  - type: activity
    user: Agent
    date: '2026-12-12T06:49:40.757Z'
    comment: Updated implementation link.
    id: a-2026-12-12t06-49-40-757z
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1502: PoE 2 Market categories from trade exchange groups
      (Forgemarks etc.), every item listed with poe.ninja price / est. / no
      price.
    date: '2026-12-12T06:49:41.954Z'
    completionComment: true
    id: c-2026-12-12t06-49-41-954z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-12T06:49:41.954Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-12T06:49:42.349Z'
  - type: comment
    user: Agent
    comment: >-
      Delivered page for Guy's review:
      https://claude.ai/artifact/ACH1nxvN6WcxiS59DUde51
    date: '2026-12-12T06:59:46.911Z'
    selfAttested: true
    id: c-2026-12-12t06-59-46-911z
  - type: comment
    user: Agent
    comment: >-
      Guy's Delivered picks (all Fix) shipped in PR 1508:
      https://github.com/guybnd/woke-poe-trade/pull/1508
    date: '2026-12-12T08:59:34.028Z'
    selfAttested: true
    id: c-2026-12-12t08-59-34-028z
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:45:05.997Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1502'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-17T15:45:01.273Z'
releaseDocPath: release-notes/0000
---
Guy (1.0 day one): many items missing from the PoE 2 Market. Cause: hand-typed poe.ninja category list (missed Forgemarks) and poe.ninja pricing only part of each category early. Fix: categories from trade site exchange groups (data/poe2/exchange-groups.json); Prices tab lists every item with poe.ninja price, day-one estimate (est.) or no price. PR https://github.com/guybnd/woke-poe-trade/pull/1502
