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
swimlane: require-input
needsAction: null
---
> **TL;DR:** With the average rule at 2 div, Heavy Belt and Leather Belt no longer show as chancing bases. Mageblood and Headhunter are about 0.3% of chances. Do we add a second trigger so a base shows when any unique on it is worth a lot?

Follow-up to WOKEPOET-1045 (PR 1664).

Day-1 prices: Heavy Belt averages about 0.43 div and Leather Belt about 0.46 div, even with Mageblood and Headhunter at 110-150 div. They are drop tier 0, so the drop weights make them about 0.3-0.4% of what a Chance Orb makes on those belts. NeverSink always showed these two, so players chasing a Mageblood lose the highlight.

Options:
- **A (recommended):** a second trigger. A base also shows when any unique it can chance into is worth at least N div (default 100 div). The card lists which trigger matched.
- B: leave it as is. The average is the honest expected value.
- C: lower the default line to 0.25 div. That gives 24 bases, belts included, and makes the filter noisy.
