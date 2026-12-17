---
id: WOKEPOET-1029
title: 'Game-exact tooltips: pin with Alt, full gem body, keyword tips, skill tabs'
status: Released
priority: Medium
effort: L
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-16T12:51:11.976Z'
    comment: Created ticket.
    id: a-2026-12-16t12-51-11-976z
  - type: comment
    user: Guy
    comment: >-
      Scope: applies after to uniques, rares, base items and every other tooltip
      too, not only gems.
    date: '2026-12-16T12:51:27.806Z'
    selfAttested: true
    id: c-2026-12-16t12-51-27-806z
  - type: activity
    user: Agent
    date: '2026-12-16T13:07:28.241Z'
    comment: >-
      Branch game-tooltips (wt\game-tooltips), 4 commits: (1) keyword data from
      the game files for both games (scripts/build-keywords.mjs →
      tips/keywords.json, poe2/keywords.json), KwText underlines in every
      tooltip kind (lookup, item, passive, listing), Alt pins (tooltip.ts
      tipPinned), nested keyword tooltips (KeywordTips.vue); (2) PoE 2 gem tabs
      from stat sets (GrantedEffectLabels.Text), weapon requirement line,
      "Attack Damage: 127%"; (3) fake-game spec tooltip-inspect.spec.ts (PoE 1
      Kongor's / PoE 2 Earthshatter), What's new + release note; (4) weapon
      classes when the game gives no string. Unit: keywords.test.ts 12/12,
      pob-weapon-sets 24/24, related suites pass. CI cloud check running. Not
      done yet: pixel polish vs in-game (fonts/header/tag line), PoE 1 has no
      tabs in game data, level breakdown lines (need character context).
    summary: >-
      4 commits on game-tooltips: keywords + Alt pin (both games), PoE 2 gem
      tabs + weapons, e2e spec, news. CI running; polish pending.
    id: a-2026-12-16t13-07-28-241z
  - type: activity
    user: Agent
    date: '2026-12-16T14:07:57.740Z'
    comment: Updated implementation link.
    id: a-2026-12-16t14-07-57-740z
  - type: comment
    user: Agent
    comment: >-
      PR 1634 is green with proof in both games: Alt pins a tooltip, the game's
      keywords open their own tooltips (stacked), PoE 2 skill tabs (Slam /
      Explosion), PoE 2 weapon requirements, Attack Damage in 1.0's wording.
      Ctrl+Space's card has all of it too. Still to come: pixel match with the
      game (frame, fonts, tag line), the PoE 2 level breakdown, and a real-game
      check of Alt while the game has focus.


      Question: merge PR 1634 now as step 1 and do the pixel match for gems,
      uniques, rares and bases in a second PR? Or keep it all on this branch
      until it's complete?
    date: '2026-12-16T14:08:00.219Z'
    id: c-2026-12-16t14-08-00-219z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-16T14:08:00.219Z'
    comment: >-
      PR 1634 is green with proof in both games: Alt pins a tooltip, the game's
      keywords open their own tooltips (stacked), PoE 2 skill tabs (Slam /
      Explosion), PoE 2 weapon requirements, Attack Damage in 1.0's wording.
      Ctrl+Space's card has all of it too. Still to come: pixel match with the
      game (frame, fonts, tag line), the PoE 2 level breakdown, and a real-game
      check of Alt while the game has focus.


      Question: merge PR 1634 now as step 1 and do the pixel match for gems,
      uniques, rares and bases in a second PR? Or keep it all on this branch
      until it's complete?
  - type: comment
    user: Guy
    comment: >-
      Merge PR 1634, then polish. PR 2 target: 1:1 with the game: proper art,
      gem icon, background, layout, and all colours (tabs included). Reference
      screenshot and measured palette are in
      E:\Git\woke\scratch\game-tooltips\ref.
    date: '2026-12-16T14:10:54.109Z'
    selfAttested: true
    id: c-2026-12-16t14-10-54-109z
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1634 (f9c76759): Alt pins tooltips, the game's keywords open
      their own tooltips in both games, PoE 2 skill tabs and weapon
      requirements. The 1:1 look (art, icon, background, colours) continues in
      WOKEPOET follow-up ticket.
    date: '2026-12-16T14:21:32.856Z'
    completionComment: true
    id: c-2026-12-16t14-21-32-856z
  - type: swimlane_change
    swimlane: require-input
    action: cleared
    user: Agent
    date: '2026-12-16T14:21:32.856Z'
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-16T14:21:32.857Z'
  - type: comment
    user: Agent
    comment: Merged as PR 1634. The look continues in WOKEPOET-1035.
    date: '2026-12-16T14:21:43.991Z'
    completionComment: true
    id: c-2026-12-16t14-21-43-991z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-16T14:21:43.991Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:44:04.812Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1634'
swimlane: null
needsAction: null
reviewState: null
version: '0'
releasedAt: '2026-12-17T15:43:55.610Z'
releaseDocPath: release-notes/0
---
> **TL;DR:** Make our tooltips look and behave like the game's: Alt pins a tooltip on screen, gems show the full stat block, underlined keywords open their own tooltip, and skills with secondary effects get tabs (Slam / Explosion). Both PoE 1 and PoE 2.

Worktree: `E:\Git\woke\wt\game-tooltips`, branch `game-tooltips`.

Order (each can ship alone):
1. Alt to pin, plus layout polish
2. Full gem body (level breakdown, cost, attack time, damage %, requirements, weapon restrictions)
3. Keywords from game files (PoE 2 KeywordPopups, PoE 1 reminder text), nested and pinnable
4. Skill effect tabs
