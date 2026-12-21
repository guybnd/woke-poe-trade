---
id: WOKEPOET-1099
title: >-
  Shell polish: icon row bag slots, one themed tip, one badge, bar names (picks
  A x6)
status: Released
priority: None
effort: L
assignee: unassigned
tags:
  - ui
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-19T14:18:03.440Z'
    comment: Created ticket.
    id: a-2026-12-19t14-18-03-440z
  - type: activity
    user: Agent
    date: '2026-12-19T16:02:52.282Z'
    comment: Updated implementation link.
    id: a-2026-12-19t16-02-52-282z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1729 (squash 71ccff39b): all six A picks.

      - Hotkey problems now show only on the Toolkit icon.

      - Icon row icons are bag slots, using PoE 2 art in PoE 2.

      - One gold badge for counts, and "New" in small caps.

      - Tips show mouse glyphs and the tool's hotkey.

      - No hint sentences: Dismiss all moved to the card head, and Ctrl+Wheel
      shows beside Size.

      - The wording now says Toolbar, All tools and Icon row.


      Safe default: a new problem brings a dismissed Toolkit icon back,
      including at start-up. The question about that is in WOKEPOET-1102.


      Proof: CI is green in both games, and help-tip.test.ts passes 21/21 (3 of
      those fail on master).
    date: '2026-12-19T16:02:56.004Z'
    completionComment: true
    id: c-2026-12-19t16-02-56-004z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-19T16:02:56.004Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T16:02:57.374Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.374Z'
subtasks:
  - WOKEPOET-1102
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1729'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Build Guy's six A picks from the shell polish pick page (icon row, toolbar, All tools, window chrome), one PR.

Pick page: https://claude.ai/artifact/HJQDY9rVzNCNNKH9JmwML9

1. Hotkey problems only on the Toolkit icon; toolbar warning slot goes.
2. Icon row icons as bag slots (PoE 2 slot art in PoE 2), copper glow when open, readouts in a bronze strip; Modern theme keeps the pill.
3. One themed tip across the shell: name, mouse glyphs, the player's hotkey chip; replaces native title tooltips on the icon row, card pin, window title bar, resize corners, grips, All tools rows.
4. No hint sentences: What's new foot goes (Dismiss all = head icon), layout menu Ctrl+wheel glyph beside Size, All tools foot empty until hover.
5. Names: Toolbar, All tools, Icon row in player text.
6. One gold-rimmed count badge (red for problems); "New" seal in small caps.

Both games: fake-game checks in PoE 1 and PoE 2.
