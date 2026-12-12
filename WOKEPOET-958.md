---
id: WOKEPOET-958
title: 'PoE 2: Forgemarks (Crimson Leather) missing currency view'
status: In Progress
priority: High
effort: None
assignee: unassigned
tags:
  - poe2
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-12T03:39:24.814Z'
    comment: Created ticket.
---
Price check of Crimson Leather in PoE 2 1.0 showed only the bulk list. Cause: poe.ninja files 1.0's Forgemarks & Bloodmarks in a new exchange category (Forgemarks) that background/poe2/ninja.ts never fetched. Fix: add it, learn new categories from poe.ninja's search list, Market entry, related family. Branch poe2-new-currency.
