---
id: WOKEPOET-1027
title: 'Alt+F card redesign: price card (uniques, currency) and rare card'
status: Released
priority: Medium
effort: L
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-16T12:28:39.137Z'
    comment: Created ticket.
    id: a-2026-12-16t12-28-39-137z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-16T12:28:45.500Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-16t12-28-45-500z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-16T12:28:45.501Z'
  - type: activity
    user: Agent
    date: '2026-12-16T12:34:14.197Z'
    comment: >-
      Price card (mock A/B/C) built on branch rule-card-redesign (7bb3d7b86e):
      item art + rarity-coloured name with base under it, page/section of one
      name read once, uncertain rules as one chip (maybeLabel in rule-conds.ts),
      (i) icons behind a title switch (fold alt-f.help), bigger needle knob when
      draggable, Can be art 28px, no Average row for one counted unique. Tests:
      can-be.test.ts (new case fails on master), altf-maybe.test.ts, e2e
      altf-card-head.spec.ts (PoE 1 Studded Belt, PoE 2 Eternal Spark). CI
      running. Rare card mock D waiting on Guy.
    id: a-2026-12-16t12-34-14-197z
  - type: activity
    user: Event Horizon
    date: '2026-12-16T12:59:32.503Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-16t12-59-32-503z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-16T12:59:32.508Z'
  - type: activity
    user: Agent
    date: '2026-12-16T13:06:36.874Z'
    comment: Updated implementation link.
    id: a-2026-12-16t13-06-36-874z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1630 (squash e93aec330a): Alt+F card A–D. Item header with
      art/name/base, AL beside Go to rule, one rule button that opens conditions
      + Also lists this base, Vaal "maybe" chip, help icons behind a title
      switch, compact look editor, shrunk keys that can't act, bigger Can be art
      with no Average row for a lone unique, draggable needle knob, base rank
      for identified rares. Tested PoE 1 + PoE 2 (can-be, altf-maybe,
      altf-card-head spec); CI run 49802294404 green. Mock E follows in
      WOKEPOET-1030.
    date: '2026-12-16T13:06:39.430Z'
    completionComment: true
    id: c-2026-12-16t13-06-39-430z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-16T13:06:39.430Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-16T13:06:41.232Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:06.354Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1630'
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** Clean up the Alt+F "Filter rule for this item" card: item icon, one rule path, a Vaal chip instead of two yellow lines, one ? toggle for the (i) buttons, a needle knob for bias, bigger drop-list icons, Average row only when it averages. Same for the rare card (Flanged Mace): one rule line, compact keys, compact look editor. Every current feature stays.

Mock: https://claude.ai/artifact/BnUf1N8Tg8XyBq6ouwnPeR (A/B/C price card, approved 2026-12-16; D rare card pending).
Worktree: E:\Git\woke\wt\rule-card-redesign (branch rule-card-redesign).
