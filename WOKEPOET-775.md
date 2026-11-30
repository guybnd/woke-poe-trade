---
id: WOKEPOET-775
title: 'Loot: Boss drops, also world drops section is always empty'
status: In Progress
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
    date: '2026-11-30T03:52:31.256Z'
    comment: Created ticket.
    id: a-2026-11-30t03-52-31-256z
  - type: status_change
    from: Require Input
    to: In Progress
    user: Agent
    date: '2026-11-30T03:56:16.125Z'
  - type: activity
    user: Agent
    date: '2026-11-30T03:56:16.884Z'
    comment: Updated implementation link.
    id: a-2026-11-30t03-56-16-884z
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1187'
---
The section only took NeverSink's t3boss tier; the Loot tab's own unique lists never use that tier, so ~80 bases with a world unique and a boss-only unique (Onyx Amulet, Gold Ring...) sit in Uniques/High variance. Fix on branch boss-world-drops (wiki drop data gets a boss flag `b`). Waiting on Guy in the project thread: A every such base (recommended, built), B only where the boss unique beats the world average, C remove the section.
