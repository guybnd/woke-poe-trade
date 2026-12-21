---
id: WOKEPOET-1049
title: 'Chancing bases: Heavy Belt and Leather Belt fall under the 2 div average'
status: Require Input
priority: Medium
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-17T08:06:26.649Z'
    comment: Created ticket.
    id: a-2026-12-17t08-06-26-649z
  - type: comment
    user: Agent
    comment: >-
      Add a second trigger (any unique on the base worth ≥ 100 div) so Heavy and
      Leather Belt show again? A = yes (recommended), B = keep average only, C =
      lower the line to 0.25 div.
    date: '2026-12-17T08:06:29.342Z'
    id: c-2026-12-17t08-06-29-342z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-17T08:06:29.342Z'
    comment: >-
      Add a second trigger (any unique on the base worth ≥ 100 div) so Heavy and
      Leather Belt show again? A = yes (recommended), B = keep average only, C =
      lower the line to 0.25 div.
  - type: comment
    user: Agent
    comment: >-
      Mocked on the pick page (section 5):
      https://claude.ai/artifact/DyJD2QXb1ehWoW2XgTR1e1. Chancing page rows +
      ground labels for A second 100 div trigger with crown chip (recommended),
      B average only (tick by hand under the line), C line 0.25 div (24 bases).
      Numbers from the day-1 probe. PoE 2 bases not checked for a 100 div
      unique.
    date: '2026-12-20T01:20:24.960Z'
    selfAttested: true
    id: c-2026-12-20t01-20-24-960z
  - type: activity
    user: Agent
    date: '2026-12-21T16:07:06.205Z'
    comment: >-
      Asked the user: Heavy Belt and Leather Belt no longer show as chancing
      bases. Add a second trigger: show a base when any unique on it is worth
      100 div or more?
    id: a-2026-12-21t16-07-06-205z
swimlane: require-input
needsAction: null
promptReraised: 'require-input:Require Input'
prompt:
  kind: decision
  ask: >-
    Heavy Belt and Leather Belt no longer show as chancing bases. Add a second
    trigger: show a base when any unique on it is worth 100 div or more?
  why: >-
    Players chasing a Mageblood or Headhunter lose the highlight NeverSink
    always gave them.
  recommendation: 'A: add the 100 div trigger.'
  tldr: >-
    At the 2 div average line those belts average about 0.45 div, so they drop
    out. A adds a "jackpot unique" trigger. B keeps the average only (you tick
    bases by hand). C lowers the line to 0.25 div (24 bases, noisier).
  options:
    - 'A: 100 div trigger'
    - 'B: average only'
    - 'C: line 0.25 div'
    - Not now
  raisedBy: orchestrator
  raisedAt: '2026-12-21T16:07:06.205Z'
  raisedAtStatus: Require Input
promptAnswer: null
---
> **TL;DR:** With the average rule at 2 div, Heavy Belt and Leather Belt no longer show as chancing bases. Mageblood and Headhunter are about 0.3% of chances. Do we add a second trigger so a base shows when any unique on it is worth a lot?

Follow-up to WOKEPOET-1045 (PR 1664).

Day-1 prices: Heavy Belt averages about 0.43 div and Leather Belt about 0.46 div, even with Mageblood and Headhunter at 110-150 div. They are drop tier 0, so the drop weights make them about 0.3-0.4% of what a Chance Orb makes on those belts. NeverSink always showed these two, so players chasing a Mageblood lose the highlight.

Options:
- **A (recommended):** a second trigger. A base also shows when any unique it can chance into is worth at least N div (default 100 div). The card lists which trigger matched.
- B: leave it as is. The average is the honest expected value.
- C: lower the default line to 0.25 div. That gives 24 bases, belts included, and makes the filter noisy.
