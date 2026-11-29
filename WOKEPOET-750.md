---
id: WOKEPOET-750
title: 'Alt+F card: Can be uniques have no hover tooltip'
status: In Progress
priority: Medium
effort: XS
assignee: unassigned
tags:
  - bug
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-11-29T11:11:11.998Z'
    comment: Created ticket.
---
Hovering a unique in the Alt+F card's Can be list (unid base, e.g. Headhunter Leather Belt) shows no tooltip. Cause: CurrencyCard.vue / CurrencyItemEditor.vue use v-item-tip without importing vItemTip. Fix + source-scan guard in PR https://github.com/guybnd/woke-poe-trade/pull/1156.
