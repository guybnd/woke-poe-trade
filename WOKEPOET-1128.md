---
id: WOKEPOET-1128
title: 'Tooltip polish: drag pinned tooltips, PoE 2 unique attributes, essence table'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - tooltip
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-20T05:11:05.454Z'
    comment: Created ticket.
    id: a-2026-12-20t05-11-05-454z
  - type: activity
    user: Agent
    date: '2026-12-20T05:17:18.027Z'
    comment: >-
      Pick page for the bigger tooltip ideas + Morior Invictus requirement
      question: https://claude.ai/artifact/75ndgVkUE8S8tjRRYF6byN. Fixes on
      branch tooltip-polish, CI running.
    id: a-2026-12-20t05-17-18-027z
  - type: activity
    user: Agent
    date: '2026-12-20T05:44:08.125Z'
    comment: Updated implementation link.
    id: a-2026-12-20t05-44-08-125z
  - type: comment
    user: Agent
    comment: >-
      PR 1767 merged: drag a pinned tooltip to keep it, PoE 2 unique attribute
      requirements, essence/rune rows as a table. Batch 2 (compare, keep over
      game, number breakdown, quality fix) follows on branch tooltip-picks.
    date: '2026-12-20T05:44:09.546Z'
    completionComment: true
    id: c-2026-12-20t05-44-09-546z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-20T05:44:09.546Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-20T05:44:10.174Z'
  - type: activity
    user: Agent
    date: '2026-12-20T07:27:34.972Z'
    comment: >-
      Batch 2 merged: PR https://github.com/guybnd/woke-poe-trade/pull/1769
      (compare, keep over game with Alt, number breakdown, quality multiplies).
      Delivered page: https://claude.ai/artifact/2bdgxZ8P9p2yS92No4paRv
    id: a-2026-12-20t07-27-34-972z
  - type: activity
    user: Agent
    date: '2026-12-20T08:08:44.882Z'
    comment: >-
      PoE 2 leaks fixed and merged:
      https://github.com/guybnd/woke-poe-trade/pull/1772 (tooltip mod tiers +
      price-varies list per game).
    id: a-2026-12-20t08-08-44-882z
  - type: activity
    user: Agent
    date: '2026-12-20T14:41:07.087Z'
    comment: >-
      Follow-up from Guy ("isn't this a suffix", Perfect Essence of Command):
      essence tooltips now tag each slot row Prefix/Suffix in both games, from
      game mod data. PR https://github.com/guybnd/woke-poe-trade/pull/1780
      merged.
    id: a-2026-12-20t14-41-07-087z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:01.914Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1767'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
Guy 20 Dec: (1) attribute requirements missing on PoE 2 uniques, (2) essence mod rows: left-aligned lines, centred icons, separators, (3) drag an Alt-pinned tooltip, (4) creative ideas. Branch tooltip-polish.
