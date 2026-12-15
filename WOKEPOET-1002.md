---
id: WOKEPOET-1002
title: >-
  Prices tab round 2: one-line rows, readable labels, doubt by new price, ticks,
  chips, fold headers
status: Todo
priority: High
effort: L
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
parentId: WOKEPOET-996
history:
  - type: activity
    user: Agent
    date: '2026-12-15T05:34:28.060Z'
    comment: Created as subtask of WOKEPOET-996.
---
> **TL;DR:** Guy's round-2 picks for the loot filter Prices tab: about 17 rows a screen instead of 6, labels that read, a tag that says why a move is doubtful, a doubt rule that trusts big drops to well-traded prices, clear ticks, one line of section chips, Catch up on the Going up header, and sticky fold headers.

Pick page: https://claude.ai/artifact/XHvcWPG1b5VnZzf8SDkrrG (source `E:\Git\woke\scratch\prices-tab-mocks-2\build.mjs`). Guy's live screenshot: `E:\Git\woke\scratch\prices-tab-mocks-2\live2.webp`.

Picks (2026-12-15): density=A, label=A, reason=B, doubt=A, tick=A, chips=A, catch=A, head=A.

- **density A:** one line per row, 32px: tick, 24px art, name, labels, price, change, week, buttons on one grid.
- **label A:** the step's own drop look at full strength, 13px small caps, about 60px. Hidden is a dashed empty box.
- **reason B:** no reason line. A small ! after the name; hover gives the reason ("3 listings on poe.ninja") and the old price.
- **doubt A:** doubtful when the new price has few listings or a fake-price sign, or a rise of 10x or more. A 10x drop to a well-traded price is not doubtful: it goes to Going down, ticked (Automatic: 1-day hold).
- **tick A:** a gold filled box with ✓, a faint gold row and a gold left edge.
- **chips A:** All, the 5 biggest sections, then More N ▾. A section picked from More takes a spot on the line.
- **catch A:** no Catch up on the bar. The Going up fold header has "Apply all N".
- **head A:** gold 16px fold headers with a count badge, sticky while scrolling, with their Apply or Keep button.
- **Fixed without asking:** the change chip and the reason use the same rounding. The "?" next to Select becomes a plain help icon.
