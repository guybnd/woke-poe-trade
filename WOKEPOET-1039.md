---
id: WOKEPOET-1039
title: >-
  Overlay mouse: always-on game cursor, gold hover glow, roll past tier cap,
  mouse shortcuts
status: In Progress
priority: None
effort: L
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: Agent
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
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1657'
swimlane: require-input
needsAction: null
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
