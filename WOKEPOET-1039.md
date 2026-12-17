---
id: WOKEPOET-1039
title: >-
  Overlay mouse: always-on game cursor, gold hover glow, roll past tier cap,
  mouse shortcuts
status: Released
priority: None
effort: L
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-17T04:21:12.271Z'
    comment: Created ticket.
    id: a-2026-12-17t04-21-12-271z
  - type: activity
    user: Agent
    date: '2026-12-17T06:32:31.417Z'
    comment: Updated implementation link.
    id: a-2026-12-17t06-32-31-417z
  - type: comment
    user: Agent
    comment: >-
      Merged: drag-to-pin (#1654) and mouse shortcuts (#1655: paint to tick,
      Ctrl+click searches alone, middle-click copies whisper, mouse Back,
      right-click menu rows). Left: the cursor PR #1657 (one game cursor, gold
      glow, roll wheel past tier). All its game tests pass in both games, but it
      can't go green: the "All JS" size limit (7000 KB) is now blown on master
      itself (7000.5 KB after #1655 and #1656 merged; it was 6995.5 KB), and
      #1657 adds 0.7 KB (7001.2). The README says only you raise that limit.
      Question: raise All JS to 7100 KB (one line in testing/perf/budgets.json,
      also unblocking every other open PR), or should I hunt down ~1.5 KB of JS
      to cut instead?
    date: '2026-12-17T06:32:34.324Z'
    id: c-2026-12-17t06-32-34-324z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-17T06:32:34.324Z'
    comment: >-
      Merged: drag-to-pin (#1654) and mouse shortcuts (#1655: paint to tick,
      Ctrl+click searches alone, middle-click copies whisper, mouse Back,
      right-click menu rows). Left: the cursor PR #1657 (one game cursor, gold
      glow, roll wheel past tier). All its game tests pass in both games, but it
      can't go green: the "All JS" size limit (7000 KB) is now blown on master
      itself (7000.5 KB after #1655 and #1656 merged; it was 6995.5 KB), and
      #1657 adds 0.7 KB (7001.2). The README says only you raise that limit.
      Question: raise All JS to 7100 KB (one line in testing/perf/budgets.json,
      also unblocking every other open PR), or should I hunt down ~1.5 KB of JS
      to cut instead?
  - type: comment
    user: Agent
    comment: 'Guy: raise All JS to 7100 KB. Done in #1657.'
    date: '2026-12-17T07:02:07.653Z'
    id: c-2026-12-17t07-02-07-653z
  - type: swimlane_change
    swimlane: require-input
    action: cleared
    user: Agent
    date: '2026-12-17T07:02:07.653Z'
    comment: 'Guy: raise All JS to 7100 KB. Done in #1657.'
  - type: activity
    user: Agent
    date: '2026-12-17T07:02:08.255Z'
    comment: Updated implementation link.
    id: a-2026-12-17t07-02-08-255z
  - type: comment
    user: Agent
    comment: >-
      Shipped in three PRs:

      - #1654 drag an item row out to pin it with its price.

      - #1655 paint to tick, Ctrl+click searches a line alone, middle-click
      copies a whisper, mouse Back closes, cleaner right-click menu rows.

      - #1657 one game cursor across the overlay with a gold glow on clickables,
      and the roll wheel runs past the copy's tier up to the best tier's top.

      #1657 also raised All JS to 7100 KB (Guy's call) and fixed master's two
      red unit tests (the search groups #1652 added; the craft side lock font).
      Checked in PoE 1 and PoE 2 by fake-game specs.
    date: '2026-12-17T07:02:11.669Z'
    completionComment: true
    id: c-2026-12-17t07-02-11-669z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-17T07:02:11.669Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-17T07:02:13.345Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:00.086Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1657'
swimlane: null
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR** One game cursor everywhere in the overlay (no Windows hand flipping in), clickable things glow gold on hover, roll boxes scroll/drag past their tier, plus mouse shortcuts Guy picked on the mouse ideas mock.

Mock: https://claude.ai/artifact/Go4WjAxjdkr5oMLVV4nArt

Picked (2026-12-17):
1. Always-on dark game cursor, gold hover glow (fixes hand/arrow flip from #1612's selector list)
3. Roll scroll/drag: game ↔ cursor, go above the mod's tier cap up to the best tier's top
4. Paint to tick (preview swept range, apply on release)
5. Ctrl+click a mod = search only it
6. Middle-click a listing = copy whisper
7. Mouse Back = close top window
10. Game-style right-click menu, clearer rows
11. Drag a row out to pin it

Out: click spark, rest-on-price trend. Held currency already exists.
