---
id: WOKEPOET-1006
title: >-
  Magic gear: remember base vs category per group, with Never / Per group /
  Always menu
status: In Progress
priority: Medium
effort: M
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-15T07:01:16.278Z'
    comment: Created ticket.
    id: a-2026-12-15t07-01-16-278z
  - type: activity
    user: Agent
    date: '2026-12-15T07:06:17.015Z'
    comment: Updated implementation link.
    id: a-2026-12-15t07-06-17-015z
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1582'
---
> **TL;DR:** On magic gear, clicking the price check's item name (⇄) now remembers base type vs category per item group; a pin shows when a group starts on its base; right-click the name (or click the pin) for a menu: Never base / Per group / Always base, plus a checklist of groups.

Mock (Guy's pick, "Picked · A + B with C's checklist"): https://claude.ai/artifact/T5bpjCaMmTh2qVk7qQZAst

- Default: Per group, nothing ticked → today's behaviour (category).
- Per group: name click switches and saves for that group.
- Always / Never: all magic gear; name click switches this check only.
- Rares, fractured, exact search (Alt), jewels priced as adorned: unchanged.
- PoE 1 and PoE 2.
