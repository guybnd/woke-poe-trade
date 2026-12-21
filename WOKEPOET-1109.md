---
id: WOKEPOET-1109
title: >-
  Polish round 2: PoB builds, Lab gems, Gem versions, Atlas strategies (Guy's
  picks)
status: Released
priority: Medium
effort: XL
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-19T17:02:34.631Z'
    comment: Created ticket.
    id: a-2026-12-19t17-02-34-631z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-19T17:02:36.994Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-19t17-02-36-994z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-19T17:02:36.994Z'
  - type: activity
    user: Agent
    date: '2026-12-19T17:10:34.217Z'
    comment: >-
      Worktree wt\polish2-builds-atlas. PoB builds picks built (states, stats,
      preview, loadout strip, hints, compare) with unit + fake-game spec
      updates; Lab gems/Gem versions and Atlas being built in parallel.
    id: a-2026-12-19t17-10-34-217z
  - type: activity
    user: Event Horizon
    date: '2026-12-19T17:33:39.796Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-19t17-33-39-796z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-19T17:33:46.934Z'
  - type: activity
    user: Agent
    date: '2026-12-19T17:56:42.783Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1741 open. Local: lint,
      type checks, 2380 unit tests, 110 fake-game tests pass. Adversarial review
      done, findings fixed. Waiting on CI and master "before" screenshots for
      the proof.
    id: a-2026-12-19t17-56-42-783z
  - type: activity
    user: Agent
    date: '2026-12-19T18:05:37.137Z'
    comment: Updated implementation link.
    id: a-2026-12-19t18-05-37-137z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1741 (merged 16fdfdac4): all 16 round 2 picks for PoB
      builds, Lab gems, Gem versions and Atlas (all A; Atlas tree stepper B).
      Local: 2380 unit + 110 fake-game tests pass; CI green. PoE 1 and PoE 2
      checked for PoB builds and Gem versions; Lab gems and Atlas are PoE 1
      only. Fix proven: Atlas Try again over an undrawable fresh cache fails on
      master, passes here.
    date: '2026-12-19T18:05:41.098Z'
    completionComment: true
    id: c-2026-12-19t18-05-41-098z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-19T18:05:41.098Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T18:05:42.648Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.328Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1741'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Build Guy's 16 round 2 polish picks for PoB builds, Lab gems, Gem versions and Atlas strategies as one PR. All A, except the Atlas tree stepper, which is B (marks only).

Pick page: https://claude.ai/artifact/ANgLAgw2RCHLJQFVjnKcPP

PoB builds (PoE 1 + 2): pobstates A, pobstats A, pobinuse A, pobloadout A, pobhints A, pobcompare A.
Lab gems (PoE 1) / Gem versions (both games): labtools A, labgrid A, labrows A, gemversions A.
Atlas (PoE 1): atlthreads A, atllist A, atlresults A, atlnodes A, atlstep B, atlstates A.
