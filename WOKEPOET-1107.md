---
id: WOKEPOET-1107
title: >-
  Jewel tools polish: shared search bar, loading/retry states, notable columns,
  tags, Forbidden prices, Saved menu, Watcher's Eye, cluster picker
status: Released
priority: Medium
effort: L
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-19T17:02:30.978Z'
    comment: Created ticket.
    id: a-2026-12-19t17-02-30-978z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-19T17:02:32.361Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-19t17-02-32-361z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-19T17:02:32.361Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-19T17:33:39.796Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-19t17-33-39-796z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-19T17:33:46.014Z'
  - type: activity
    user: Agent
    date: '2026-12-19T18:06:52.939Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1744 open with all 12
      picks built. Local checks pass with PoE closed: lint, types, 2577 unit
      tests, 44 fake-game e2e in PoE 1 and PoE 2. 11 findings from the
      adversarial review are fixed. CI and the master before-shots are running.
    id: a-2026-12-19t18-06-52-939z
  - type: activity
    user: Agent
    date: '2026-12-19T18:16:37.657Z'
    comment: >-
      PR #1744 is held, not merged. Every check passes except perf: All JS is
      7121 KB against a budget of 7100, and master is already over it
      (WOKEPOET-1113, Guy decides). The PR adds about 16 KB. CI's layout-audit
      failure is fixed (the screen-reader spans now use sr-only). The ## Proof
      section has the master-fail lines and the before/after sheet.
    id: a-2026-12-19t18-16-37-657z
  - type: activity
    user: Agent
    date: '2026-12-20T00:56:51.393Z'
    comment: Updated implementation link.
    id: a-2026-12-20t00-56-51-393z
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1744 (27236b679). All 12 jewel-tools polish picks shipped. The
      Jewel searcher's tabs and Watcher's Eye share a search bar. Loading shows
      skeleton rows, and a failure shows Try again. Megalomaniac notables are in
      two columns. Tag chips have icons. There is one build strip. Forbidden has
      a fixed price column. A Saved menu with a count badge. Watcher's Eye gets
      # range rows, Search on trade and a + Aura chip. The cluster picker gets
      art and key caps, and the spot ring is new. Checked in PoE 1 and PoE 2
      with fake-game e2e and unit tests. All of CI is green.
    date: '2026-12-20T00:56:55.896Z'
    completionComment: true
    id: c-2026-12-20t00-56-55-896z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-20T00:56:55.896Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-20T00:56:58.235Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.280Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1744'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** Build Guy's 12 picks (all A) from the jewel tools polish page (round 2). PoE 1 and PoE 2.

Pick page: https://claude.ai/artifact/HKWXV9c5dDyby3cM7FVgwx (source `E:\Git\woke\scratch\polish2-jewels\build.mjs`).

1. foot: one footer bar on every Jewel searcher tab: rule chip, unit coin in price box, Clear/Save/Search order.
2. states: placeholder rows while loading, Try again strip on failure (Jewel searcher + Watcher's Eye).
3. notables: Megalomaniac notables as two columns of rows with a fixed weight column.
4. tags: Rare jewels' tag icons/colours on every tab, crown for main-skill tags.
5. forbidden (PoE 1): fixed price cell, icon buttons, retry in place.
6. source: one build strip under the tabs.
7. saved: one Saved button + count badge + menu (Rare jewels, Watcher's Eye).
8. werows (PoE 1): roll range column that becomes the Min box when ticked.
9. wefoot: main button becomes "Search on trade" when need < all.
10. weauras: build name only, gold dot on build auras, "+ Aura" chip.
11. ctpick (PoE 1): cluster art on size tabs, key caps footer.
12. ctspot (PoE 1): ring glyph with the spot lit.
