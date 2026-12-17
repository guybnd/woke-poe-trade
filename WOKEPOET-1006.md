---
id: WOKEPOET-1006
title: >-
  Magic gear: remember base vs category per group, with Never / Per group /
  Always menu
status: Released
priority: Medium
effort: M
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: Guy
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
  - type: activity
    user: Agent
    date: '2026-12-15T08:21:46.704Z'
    comment: Updated implementation link.
    id: a-2026-12-15t08-21-46-704z
  - type: comment
    user: Agent
    comment: >-
      Shipped in #1582 (df789ff734): magic gear remembers base type vs category
      per group from the name click; pin when a check starts on the base;
      right-click the name for Never / Per group / Always plus a checklist of
      groups (menu loads on demand). PoE 1 and PoE 2: unit test
      magic-base-start.test.ts (5) and fake-game magic-base-start.spec.ts (poe1,
      poe2, rare) pass in CI run 49493993838. Startup JS budget 1640 → 1645 KB
      (Guy's OK). What's new lines price-check-magic-base(-poe2), release note
      magic-base-pin.md.
    date: '2026-12-15T08:21:51.733Z'
    completionComment: true
    id: c-2026-12-15t08-21-51-733z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-15T08:21:51.733Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-15T08:21:53.227Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:20.406Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1582'
needsAction: null
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
> **TL;DR:** On magic gear, clicking the price check's item name (⇄) now remembers base type vs category per item group; a pin shows when a group starts on its base; right-click the name (or click the pin) for a menu: Never base / Per group / Always base, plus a checklist of groups.

Mock (Guy's pick, "Picked · A + B with C's checklist"): https://claude.ai/artifact/T5bpjCaMmTh2qVk7qQZAst

- Default: Per group, nothing ticked → today's behaviour (category).
- Per group: name click switches and saves for that group.
- Always / Never: all magic gear; name click switches this check only.
- Rares, fractured, exact search (Alt), jewels priced as adorned: unchanged.
- PoE 1 and PoE 2.
