---
id: WOKEPOET-1002
title: >-
  Prices tab round 2: one-line rows, readable labels, doubt by new price, ticks,
  chips, fold headers
status: Released
priority: High
effort: L
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Guy
parentId: WOKEPOET-996
history:
  - type: activity
    user: Agent
    date: '2026-12-15T05:34:28.060Z'
    comment: Created ticket.
    id: a-2026-12-15t05-34-28-060z
  - type: activity
    user: Agent
    date: '2026-12-15T05:34:28.060Z'
    comment: Created as subtask of WOKEPOET-996.
    id: a-2026-12-15t05-34-28-060z
  - type: activity
    user: claude-code@GUY-PC
    date: '2026-12-15T05:44:58.569Z'
    comment: Claimed by claude-code@GUY-PC
    id: a-2026-12-15t05-44-58-569z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@GUY-PC
    date: '2026-12-15T05:44:58.569Z'
  - type: activity
    user: Agent
    date: '2026-12-15T05:45:01.082Z'
    comment: >-
      All picks built in one PR:
      https://github.com/guybnd/woke-poe-trade/pull/1572 (branch
      prices-tab-round2). Unit tests pass locally. The new doubt tests fail on
      master's step-hold.ts as expected. Waiting on CI for the PoE 1 and PoE 2
      fake-game specs.
    id: a-2026-12-15t05-45-01-082z
  - type: activity
    user: Agent
    date: '2026-12-15T05:59:59.923Z'
    comment: Updated implementation link.
    id: a-2026-12-15t05-59-59-923z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR #1572 (merged as aa7dfe0162).

      - One 32px line per row.

      - Step labels at full strength; pale text takes the border colour.

      - A ! with the reason on hover, rounded like the change chip.

      - doubt=A: bigJump covers rises only. A solid 10x drop goes to Going down
      and waits 1 day in Automatic.

      - Gold ticks with a lit row.

      - One chip line with More.

      - Catch up moved to "Apply all N" on the Going up header.

      - Gold 16px sticky fold headers with a count.

      - Plain help icon.

      Tested in PoE 1 and PoE 2 (fake-game spec). New doubt tests fail on
      master. Proof: https://claude.ai/artifact/3JDmuziKCvTMjbn1xZyQuZ
    date: '2026-12-15T06:00:03.821Z'
    completionComment: true
    id: c-2026-12-15t06-00-03-821z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-15T06:00:03.821Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-15T06:00:05.771Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:24.646Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1572'
reviewState: null
version: '000'
releasedAt: '2026-12-17T15:44:36.116Z'
releaseDocPath: release-notes/000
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
