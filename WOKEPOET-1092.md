---
id: WOKEPOET-1092
title: Pin a trade search open to buy several items from one search
status: Released
priority: Medium
effort: M
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-19T14:00:41.716Z'
    comment: Created ticket.
    id: a-2026-12-19t14-00-41-716z
  - type: comment
    user: Agent
    comment: >-
      New feature from your Price check polish comment. Before I mock it: when
      you buy from a pinned search, should it be (A) the whole price check
      window kept open and see-through until hovered, or (B) a small pinned
      strip of just the listings, with rows you've whispered ticked off? And
      should pinning be a pin button in the title bar, a hotkey, or both? I'll
      put both shapes on a pick page once you say which way leans right, or say
      "mock both".
    date: '2026-12-19T14:00:45.969Z'
    id: c-2026-12-19t14-00-45-969z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-19T14:00:45.969Z'
    comment: >-
      New feature from your Price check polish comment. Before I mock it: when
      you buy from a pinned search, should it be (A) the whole price check
      window kept open and see-through until hovered, or (B) a small pinned
      strip of just the listings, with rows you've whispered ticked off? And
      should pinning be a pin button in the title bar, a hotkey, or both? I'll
      put both shapes on a pick page once you say which way leans right, or say
      "mock both".
  - type: comment
    user: Agent
    comment: >-
      Mocked on the pick page (sections 1 and 2):
      https://claude.ai/artifact/DyJD2QXb1ehWoW2XgTR1e1. 1: A whole window kept,
      B small pinned strip of listings with bought rows ticked (recommended:
      price checks keep working while it's up), C leave it. 2: A pin button +
      unset key (recommended), B button only, C key only. Shown over a seller's
      hideout in PoE 1 and PoE 2.
    date: '2026-12-20T01:20:12.524Z'
    selfAttested: true
    id: c-2026-12-20t01-20-12-524z
  - type: activity
    user: Agent
    date: '2026-12-20T04:33:23.657Z'
    comment: >-
      New pick page (old one was gone):
      https://claude.ai/artifact/DRu4JEKWZd5FLvRLAanji4. 1: A whole window / B
      listings strip pin (rec) / C key reopens last search. 2: button + optional
      key (rec) / button only.
    id: a-2026-12-20t04-33-23-657z
  - type: comment
    user: Agent
    comment: >-
      Guy picked A + C (pinned see-through window, and price check key on empty
      space reopens last check) with pin button + optional unset key.
    date: '2026-12-20T04:43:33.592Z'
    id: c-2026-12-20t04-43-33-592z
  - type: swimlane_change
    swimlane: require-input
    action: cleared
    user: Agent
    date: '2026-12-20T04:43:33.592Z'
    comment: >-
      Guy picked A + C (pinned see-through window, and price check key on empty
      space reopens last check) with pin button + optional unset key.
  - type: activity
    user: Agent
    date: '2026-12-20T04:43:40.147Z'
    comment: Updated description.
    id: a-2026-12-20t04-43-40-147z
  - type: status_change
    from: Grooming
    to: Todo
    user: Agent
    date: '2026-12-20T04:43:42.617Z'
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-20T04:43:44.733Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-20t04-43-44-733z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-20T04:43:44.733Z'
  - type: activity
    user: Event Horizon
    date: '2026-12-20T05:14:21.397Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-20t05-14-21-397z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-20T05:14:21.410Z'
  - type: activity
    user: Agent
    date: '2026-12-20T05:30:11.203Z'
    comment: Updated implementation link.
    id: a-2026-12-20t05-30-11-203z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1765: pin button keeps the price check open (see-through
      until hovered, non-exclusive), close unpins, optional unset pin key on
      Hotkeys; price check key on empty space reopens the last check. Tested PoE
      1 + PoE 2 in fake-game specs. Open: hover/Travel on a pinned window in the
      real game.
    date: '2026-12-20T05:30:14.117Z'
    completionComment: true
    id: c-2026-12-20t05-30-14-117z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-20T05:30:14.117Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-20T05:30:16.839Z'
  - type: activity
    user: Agent
    date: '2026-12-20T06:14:03.055Z'
    comment: >-
      Follow-up PR 1768 merged: the last check reopened on empty space (Ctrl+D
      or Alt+D) stays open like Alt+D instead of closing on the first mouse move
      (Guy's dev build report).
    id: a-2026-12-20t06-14-03-055z
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.039Z'
swimlane: null
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1765'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Pin the price check window open (see-through until hovered) so Guy can buy several items from one search, and let the price check key on empty space reopen the last check. Picks A + C, button + optional key (pick page https://claude.ai/artifact/DRu4JEKWZd5FLvRLAanji4).

Guy's comment on the Price check polish page (2026-12-19): "we need some way to 'pin' a trade search open (but opaque\translucent when i dont hover it) so i can go and buy multiple things from the same search one after the other, if im trying to buy in bulk. today it closes the window after i go to the first buy and i cant go back to it in any way."

Today: the price check window has hide-on-blur, so whispering or loading into a seller's hideout closes it, and the search can't be reopened.

## Acceptance criteria
- [ ] A pin button in the price check title bar keeps the window open when the game takes focus; while pinned it is see-through when the mouse is off it and solid on hover. Clicking it again (or the close button) unpins/closes.
- [ ] An optional "Pin price check" hotkey in Settings, unset by default, toggles the pin.
- [ ] Pressing the price check key with nothing readable under the mouse reopens the last check as it was (listings, whispered marks), instead of doing nothing.
- [ ] A new price check while pinned replaces the content and stays pinned (one window).
- [ ] Works in PoE 1 and PoE 2, with tests for both.
