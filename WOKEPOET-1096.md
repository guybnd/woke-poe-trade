---
id: WOKEPOET-1096
title: 'Craft on uniques: merge Rolls and Socketed views, hide crafting-only runes'
status: Released
priority: Low
effort: M
assignee: unassigned
tags:
  - craft
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-19T14:17:57.009Z'
    comment: Created ticket.
    id: a-2026-12-19t14-17-57-009z
  - type: comment
    user: Agent
    comment: >-
      Pick page for Guy: https://claude.ai/artifact/3prjEiqB11GZ858chnpodm (1:
      one view for a unique, Rolls + Socketed; 2: crafting-only runes on a
      unique: leave out / fold / fade). Open: whether Astrid's Creativity
      (crafted modifiers) matters on a unique is unchecked.
    date: '2026-12-19T14:40:17.409Z'
    selfAttested: true
    id: c-2026-12-19t14-40-17-409z
  - type: comment
    user: Agent
    comment: >-
      Your picks are needed on
      https://claude.ai/artifact/3prjEiqB11GZ858chnpodm:

      1. A unique in one view (A: stacked, recommended; B: side by side; C: keep
      tabs).

      2. Crafting-only runes on a unique (A: leave out with a count,
      recommended; B: fold; C: fade).


      The build starts once both are picked.
    date: '2026-12-19T14:58:01.444Z'
    id: c-2026-12-19t14-58-01-444z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-19T14:58:01.444Z'
    comment: >-
      Your picks are needed on
      https://claude.ai/artifact/3prjEiqB11GZ858chnpodm:

      1. A unique in one view (A: stacked, recommended; B: side by side; C: keep
      tabs).

      2. Crafting-only runes on a unique (A: leave out with a count,
      recommended; B: fold; C: fade).


      The build starts once both are picked.
  - type: comment
    user: Agent
    comment: >-
      Guy picked on the mock (20 Dec, 01:07): merge = A (one stacked view for a
      unique: Rolls, then Socketed), craftonly = B (crafting-only runes in a
      folded group at the bottom, closed). He also asked to add Vaal outcomes to
      the view, including the special ones (Architect's Orb, cultivation).
    date: '2026-12-20T01:08:16.423Z'
    id: c-2026-12-20t01-08-16-423z
  - type: swimlane_change
    swimlane: require-input
    action: cleared
    user: Agent
    date: '2026-12-20T01:08:16.423Z'
    comment: >-
      Guy picked on the mock (20 Dec, 01:07): merge = A (one stacked view for a
      unique: Rolls, then Socketed), craftonly = B (crafting-only runes in a
      folded group at the bottom, closed). He also asked to add Vaal outcomes to
      the view, including the special ones (Architect's Orb, cultivation).
  - type: activity
    user: Agent
    date: '2026-12-20T01:08:26.913Z'
    comment: Updated description.
    id: a-2026-12-20t01-08-26-913z
  - type: status_change
    from: Grooming
    to: Todo
    user: Agent
    date: '2026-12-20T01:08:28.710Z'
  - type: status_change
    from: Todo
    to: In Progress
    user: Agent
    date: '2026-12-20T01:16:58.575Z'
  - type: activity
    user: Agent
    date: '2026-12-20T01:40:18.462Z'
    comment: Updated implementation link.
    id: a-2026-12-20t01-40-18-462z
  - type: comment
    user: Agent
    comment: >-
      Merged PR 1752 (squash d90e0c4). In PoE 1 and PoE 2, a unique opens in one
      view with no tabs:

      - Implicits

      - Rolls

      - Socketed (PoE 2)

      - Corruption: before corruption, the Vaal Orb's outcomes, with the
      Headhunter and Strugglescream specials. Corrupted in PoE 2: the
      Architect's Orb and the Vaal Cultivation Orb, using each Vaal unique's own
      pool.


      Crafting-only runes (Serle's, Medved's, Astrid's) sit in a closed group at
      the end of the rune list. Tests: craft-rune-craft-only.test.ts and
      craft-uniques.spec.ts (Briskwrap, Eternal Spark, Carcass Jack). CI is
      green.
    date: '2026-12-20T01:40:24.138Z'
    completionComment: true
    id: c-2026-12-20t01-40-24-138z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-20T01:40:24.138Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-20T01:40:28.858Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.224Z'
swimlane: null
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1752'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** On a unique in Craft, show its Rolls, Socketed runes and Vaal outcomes in one stacked view; runes that only matter for crafting fold away at the bottom. Picked by Guy 20 Dec (merge A, craftonly B).

Mock: https://claude.ai/artifact/3prjEiqB11GZ858chnpodm

## Plan
- A unique opens Craft on one view, no tab row: Implicits, Rolls (bars + Divine numbers), Socketed (PoE 2 only), Vaal Orb outcomes.
- Crafting-only runes (`N Prefix/Suffix Modifier allowed`, `Can roll X modifiers`, `additional Crafted Modifiers`) move to a closed group at the end, "Only matter when crafting".
- Vaal block lists what corrupting this unique can do, special outcomes included (Architect's Orb, cultivation), with odds where the data has them.
- Rares keep their tabs.

## Acceptance criteria
- [ ] A PoE 2 unique with sockets (Briskwrap) shows Rolls, Socketed and Vaal outcomes in one view with no tabs.
- [ ] A PoE 1 unique shows the same view without Socketed.
- [ ] Crafting-only runes sit in a folded group, closed by default.
- [ ] Fake-game spec in PoE 1 and PoE 2; release note; PR with Proof.

Open: whether Astrid's Creativity (crafted modifiers) matters on a unique is unchecked; it goes in the folded group, so nothing is lost.
