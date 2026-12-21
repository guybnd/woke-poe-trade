---
id: WOKEPOET-865
title: 'PoE 2 Ctrl+Space full parity: inventory + missing data'
status: Released
priority: High
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-01T13:45:29.134Z'
    comment: Created ticket.
    id: a-2026-12-01t13-45-29-134z
  - type: activity
    user: Agent
    date: '2026-12-01T13:49:22.045Z'
    comment: >-
      Inventory + pick page: https://claude.ai/artifact/QSLpv6FYiuE1xrJtJDNX6H
      (6 picks). Building recommended: map cards, essences by mod, corruption
      enchants, waystone presets, PoE 2 examples.
    id: a-2026-12-01t13-49-22-045z
  - type: activity
    user: Agent
    date: '2026-12-01T14:51:50.002Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1361 open; review fixes
      in; waiting on CI.
    id: a-2026-12-01t14-51-50-002z
  - type: activity
    user: Agent
    date: '2026-12-01T15:43:22.921Z'
    comment: Updated implementation link.
    id: a-2026-12-01t15-43-22-921z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1361. PoE 2 Ctrl+Space now has: map cards (122 maps, boss
      names, your runs), essences by mod and slot, Vaal Orb outcomes (101
      enchantments, worked out from the real base tags), a things-to-try list,
      "dangerous waystone mods" plus 15 Map mods presets, and base drop levels.
      Picks are still open on https://claude.ai/artifact/QSLpv6FYiuE1xrJtJDNX6H.
    date: '2026-12-01T15:43:27.233Z'
    completionComment: true
    id: c-2026-12-01t15-43-27-233z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-01T15:43:27.233Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-01T15:43:30.214Z'
  - type: activity
    user: Agent
    date: '2026-12-01T16:01:44.341Z'
    comment: >-
      Follow-up merged: PR https://github.com/guybnd/woke-poe-trade/pull/1365
      adds gem numbers by level and recommended supports to PoE 2 gem cards
      (gem-levels.json is now a poe2-refresh step).
    id: a-2026-12-01t16-01-44-341z
  - type: activity
    user: Agent
    date: '2026-12-02T01:06:53.133Z'
    comment: >-
      Guy picked all A on https://claude.ai/artifact/QSLpv6FYiuE1xrJtJDNX6H.
      That matches what is live, so nothing switches. For launch-day prices
      (Later): after 1.0 on 11 Dec, check what poe.ninja PoE 2 is missing.
    id: a-2026-12-02t01-06-53-133z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:03.714Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1361'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Inventory every info source PoE 1 Ctrl+Space uses, mark PoE 2 relevance/have/missing, import missing data (poe2db, RePoE poe2, poe.ninja), wire into PoE 2 providers. Thread: Ctrl+Space parity overnight. Worktree wt\poe2-cs-parity.
