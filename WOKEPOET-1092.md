---
id: WOKEPOET-1092
title: Pin a trade search open to buy several items from one search
status: Grooming
priority: Medium
effort: M
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: Agent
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
swimlane: require-input
needsAction: null
---
> **TL;DR:** Guy wants to pin the price check's listings open (see-through until hovered) so he can buy several items from one search, one after another.

Guy's comment on the Price check polish page (https://claude.ai/artifact/DCYybHqdGf4wctiSB5v9ff, 2026-12-19): "we need some way to 'pin' a trade search open (but opaque\translucent when i dont hover it) so i can go and buy multiple things from the same search one after the other, if im trying to buy in bulk. today it closes the window after i go to the first buy and i cant go back to it in any way."

Today: the price check window has hide-on-blur, so travelling to a seller's hideout (or whispering and tabbing to the game) closes it, and the search can't be reopened.

Needs a pick page: how to pin (pin button in the title bar / a hotkey), what shows while pinned (all listings vs a compact strip, bought rows ticked off), see-through level, how to unpin, how it reopens after a hideout load.
