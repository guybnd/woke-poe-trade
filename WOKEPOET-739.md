---
id: WOKEPOET-739
title: 'Loot filter Alt+F card: unchanged price edit pins rounded price over poe.ninja'
status: In Progress
priority: None
effort: None
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-29T06:05:30.113Z'
    comment: Created ticket.
---
> **TL;DR:** Clicking the price chip (~0.47c each ✎) and leaving without changing it saved the 3-figure rounded price as your own. Fix: unchanged = no-op; typing ninja's shown price = ninja again.

PR: https://github.com/guybnd/woke-poe-trade/pull/1134

Existing accidental overrides: Guy's loot filter history shows one, Vaal Orb price 0.465 (with mult 1.7). Reset with ↺ poe.ninja on its Alt+F card.
