---
id: WOKEPOET-768
title: 'Chaos Orb card: graph + bulk summary slop + junk 1-div listings'
status: In Progress
priority: Medium
effort: None
assignee: unassigned
tags:
  - price-check
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-30T02:58:57.865Z'
    comment: Created ticket.
    id: a-2026-11-30t02-58-57-865z
  - type: activity
    user: Agent
    date: '2026-11-30T03:00:42.627Z'
    comment: >-
      Graph fix PR 1182 (review clean, CI running). Picks for summary look +
      junk-ask fix: https://claude.ai/artifact/D58k8YqM1tWmfJdEtxMez2
    id: a-2026-11-30t03-00-42-627z
  - type: activity
    user: Agent
    date: '2026-11-30T03:02:38.609Z'
    comment: >-
      PR 1182 (graph) merged. Still open: summary look + junk-ask fix (X/Y/Z),
      waiting on Guy's picks. Also Buy line 127 div (real ~63): remainder lot
      filled from 1-div junk.
    id: a-2026-11-30t03-02-38-609z
---
Guy (2026-11-30): Chaos Orb hover card has no graph; bulk summary block above the window card is wordy; numbers look wrong (1 div each ≈ 144c, live 14260% over ninja).

Findings: graph was empty by design (chaosOrbRow graph: []). Fix PR 1182 uses the Divine Orb line inverted.
Numbers: trade-site divine side for Chaos Orb (Covens, online) had 12 offers: 1 real (2 div : 240c), 11 junk "1 div : 1 chaos" (stray stash notes). Median = 1 div. The real offer was flagged as "far under the rest". Not inverted math; junk listings beat the median. Open until Guy confirms a fix (mock picks).
