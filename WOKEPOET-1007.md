---
id: WOKEPOET-1007
title: 'PoE 2 price check: granted skill levels, item level chip, folding sections'
status: Released
priority: None
effort: M
assignee: unassigned
tags:
  - poe2
  - price-check
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-15T07:27:06.331Z'
    comment: Created ticket.
    id: a-2026-12-15t07-27-06-331z
  - type: activity
    user: Agent
    date: '2026-12-15T07:28:06.853Z'
    comment: >-
      Implemented on branch skill-ilvl-filters (worktree wt/skill-ilvl-filters).
      Local: poe2-skill-ilvl.test.ts 9/9, skill-ilvl-poe1.test.ts 3/3,
      poe2-price-picks.test.ts 34/34; same new PoE 2 tests on master code: 8/9
      fail. CI run pending; fake-game spec price-check-folds.spec.ts runs in CI.
    id: a-2026-12-15t07-28-06-853z
  - type: activity
    user: Agent
    date: '2026-12-15T07:37:13.105Z'
    comment: Updated implementation link.
    id: a-2026-12-15t07-37-13-105z
  - type: comment
    user: Agent
    comment: >-
      PR #1586 is green except two checks. (1) Startup JS is 1642.2 KB, budget
      1640. Master sits at 1639.1 with 0.9 KB of room, and this adds about 3 KB:
      folding sections, the Skill/Sockets columns, granted skills in the listing
      tooltip, and the What's new line. (2) loot-filter-parity 'Rune of
      Acrobatics' fails on master too, so it isn't from this PR. Question: raise
      the startup budget to 1645 KB for this PR, or should I cut something to
      fit (e.g. drop the What's new Show me sample, or the results columns)?
    date: '2026-12-15T08:00:13.260Z'
    id: c-2026-12-15t08-00-13-260z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-15T08:00:13.260Z'
    comment: >-
      PR #1586 is green except two checks. (1) Startup JS is 1642.2 KB, budget
      1640. Master sits at 1639.1 with 0.9 KB of room, and this adds about 3 KB:
      folding sections, the Skill/Sockets columns, granted skills in the listing
      tooltip, and the What's new line. (2) loot-filter-parity 'Rune of
      Acrobatics' fails on master too, so it isn't from this PR. Question: raise
      the startup budget to 1645 KB for this PR, or should I cut something to
      fit (e.g. drop the What's new Show me sample, or the results columns)?
  - type: comment
    user: Agent
    comment: 'Guy: raise startup JS budget to 1645.'
    date: '2026-12-15T08:05:09.488Z'
    id: c-2026-12-15t08-05-09-488z
  - type: swimlane_change
    swimlane: require-input
    action: cleared
    user: Agent
    date: '2026-12-15T08:05:09.488Z'
    comment: 'Guy: raise startup JS budget to 1645.'
  - type: comment
    user: Agent
    comment: >-
      Master already moved the startup budget to 1645 itself (#1582) and used
      that room, so with master merged this PR measures 1645.7 KB against 1645.
      Everything else is green (the e2e marks are first tries that passed on
      retry). Question: raise the startup JS budget to 1650 KB?
    date: '2026-12-15T08:33:09.737Z'
    id: c-2026-12-15t08-33-09-737z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-15T08:33:09.737Z'
    comment: >-
      Master already moved the startup budget to 1645 itself (#1582) and used
      that room, so with master merged this PR measures 1645.7 KB against 1645.
      Everything else is green (the e2e marks are first tries that passed on
      retry). Question: raise the startup JS budget to 1650 KB?
  - type: comment
    user: Agent
    comment: 'Guy: raise startup JS budget to 1650.'
    date: '2026-12-15T08:55:16.962Z'
    id: c-2026-12-15t08-55-16-962z
  - type: swimlane_change
    swimlane: require-input
    action: cleared
    user: Agent
    date: '2026-12-15T08:55:16.962Z'
    comment: 'Guy: raise startup JS budget to 1650.'
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1586 (merged 00003f054a). PoE 2 granted skill rows read
      "(Max Level N)" and are ticked at 19+ or the cap; skill-granting uniques
      get an iLvl chip; a corrupted extra socket is ticked. Item, Grants skill
      and Runes fold (start folded, remembered, open when a row in them is
      ticked). The listing tooltip lists granted skills; Skill and Sockets
      result columns. Startup JS budget raised to 1650 KB (Guy). Full CI green.
    date: '2026-12-15T09:07:37.253Z'
    completionComment: true
    id: c-2026-12-15t09-07-37-253z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-15T09:07:37.253Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-15T09:07:40.964Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:19.788Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1586'
swimlane: null
needsAction: null
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
---
> **TL;DR:** Screamcatcher showed no item level or Eternal Screams level filter, and listings hid skill levels. Fix: skill rows read "(Max Level N)", auto-tick at 19+/cap; item level chip on skill-granting uniques; corrupted extra socket ticked; Item / Grants skill / Runes sections fold (start folded, remembered, open when ticked); listing tooltip shows granted skills; Skill + Sockets result columns.

Guy's request 2026-12-15 (Screamcatcher paste). Fold scope picked: all but mods.

Branch: skill-ilvl-filters
