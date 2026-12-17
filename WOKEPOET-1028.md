---
id: WOKEPOET-1028
title: 'Price check: group mods under Prefixes/Suffixes, "1 empty" chip in the heading'
status: Released
priority: Medium
effort: M
assignee: unassigned
tags:
  - price-check
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-16T12:40:58.473Z'
    comment: Created ticket.
    id: a-2026-12-16t12-40-58-473z
  - type: activity
    user: Agent
    date: '2026-12-16T12:49:35.080Z'
    comment: Updated implementation link.
    id: a-2026-12-16t12-49-35-080z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1629 (merged): a rare's mods sit under Prefixes n/3 and
      Suffixes n/3; a side with room has a "+ 1 empty" chip at the right end of
      its heading that adds or removes that side's open-affix row. PoE 1 now
      offers it on any uncorrupted rare with room, and a side with 2+ open
      searches "at least one empty or crafted". "Add a mod" is centred in
      Tooltip lines. Unit tests and a fake-game spec cover PoE 1 and PoE 2 in
      both looks.
    date: '2026-12-16T13:40:37.961Z'
    completionComment: true
    id: c-2026-12-16t13-40-37-961z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-16T13:40:37.961Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-16T13:40:40.780Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:05.371Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1629'
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** In the price check's Tooltip lines look, rare mods sit under "Prefixes n/3" and "Suffixes n/3" headings. A side with room shows a "+ 1 empty" chip at the right end of its heading; clicking it adds a ticked "1 Empty Prefix/Suffix" line to that group. This replaces the bottom open-modifier row.

Guy's picks (2026-12-16) on https://claude.ai/artifact/MyNJiGx47yZAQGfE6y9hZK : side=C, open=A, combined design confirmed ("Yes, build it"), chip at the right end, "Add a mod" line centred. No "either side" search: each side has its own line.

PoE 1 and PoE 2. PoE 1 label: "1 Empty or Crafted Suffix".
