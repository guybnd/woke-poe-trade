---
id: WOKEPOET-1080
title: >-
  Net worth, Sales, Session analytics: drop their own div/chaos switches for the
  unit pick
status: Grooming
priority: None
effort: None
assignee: unassigned
tags:
  - feature
createdBy: Agent
updatedBy: System
parentId: WOKEPOET-1071
history:
  - type: activity
    user: Agent
    date: '2026-12-19T08:53:26.297Z'
    comment: Created ticket.
    id: a-2026-12-19t08-53-26-297z
  - type: activity
    user: Agent
    date: '2026-12-19T08:53:26.297Z'
    comment: Created as subtask of WOKEPOET-1071.
    id: a-2026-12-19t08-53-26-297z
  - type: comment
    user: Agent
    comment: >-
      Question for Guy: with Exalted or Chaos picked, should Net worth's table,
      PoE 2 Sales and Session analytics read (A) your unit under a divine and
      div from one divine up, (B) strictly your unit ("16,000 ex/h"), or (C)
      always divines? I recommend A.
    date: '2026-12-19T08:53:29.769Z'
    selfAttested: true
    id: c-2026-12-19t08-53-29-769z
  - type: comment
    user: Agent
    comment: >-
      Mocked on the pick page (section 6):
      https://claude.ai/artifact/DyJD2QXb1ehWoW2XgTR1e1. Still open on master:
      Net worth Each/Total coin buttons (ItemTable.vue) and PoE 2 Sales/Stash
      div|ex switch (WidgetSalesPoe2.vue, salesUnit). Session analytics' own
      switch already went in #1739 and reads strictly in the unit (B's way).
      Mocked A (recommended), B, C on a PoE 1 table and PoE 2 Sales.
    date: '2026-12-20T01:20:26.041Z'
    selfAttested: true
    id: c-2026-12-20t01-20-26-041z
  - type: activity
    user: System
    date: '2026-12-21T01:38:18.473Z'
    comment: >-
      Migrated from "Require Input" status to swimlane. Previous status
      "Grooming" restored.
    id: a-2026-12-21t01-38-18-473z
  - type: status_change
    from: Require Input
    to: Grooming
    user: System
    date: '2026-12-21T01:38:18.474Z'
needsAction: null
swimlane: require-input
---
> **TL;DR:** Net worth's item table (Each/Total), PoE 2 Sales and Session analytics each have their own div/chaos switch, and all three default to divines. Pick "where A" removes them so they follow your one unit. Question: with Exalted or Chaos picked, what do these big-number views show?

Split out of WOKEPOET-1075 so the rest ships. Today, with defaults, these read in divines ("+4.2 div/h", net worth Total "38 div"). The unit setting is worded "Prices under a divine: Exalted / Chaos / Divines".

- **A (recommended):** Divines picked: all in div. Exalted or Chaos picked: each number in your unit under a divine, div from one divine up (net worth cells get their own orb icon; analytics charts pick div when their biggest value is a divine or more).
- **B:** strictly your unit: "16,000 ex/h", net worth Total "15,000 ex".
- **C:** keep divines in these three always; the pick only changes prices under a divine elsewhere.
