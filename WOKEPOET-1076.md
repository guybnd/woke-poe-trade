---
id: WOKEPOET-1076
title: >-
  Tooltips: colour damage types, Life/Mana/ES, keywords by kind, rolls, essence
  gear groups
status: Released
priority: Medium
effort: L
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-19T05:03:50.968Z'
    comment: Created ticket.
    id: a-2026-12-19t05-03-50-968z
  - type: activity
    user: claude-code@guy-pc
    date: '2026-12-19T05:03:52.513Z'
    comment: Claimed by claude-code@guy-pc
    id: a-2026-12-19t05-03-52-513z
  - type: status_change
    from: Todo
    to: In Progress
    user: claude-code@guy-pc
    date: '2026-12-19T05:03:52.513Z'
  - type: activity
    user: Agent
    date: '2026-12-19T05:14:20.069Z'
    comment: >-
      Built on branch tooltip-word-colours (wt\tooltip-colours):
      element-words.ts + item-words.css (full colour, Life/Mana/ES, ailments,
      roll/range), KwText buff keywords gold, gear-groups.ts tags with art (PoE
      2 essences/runes, PoE 1 essences). Unit tests tooltip-words.test.ts 9/9 (6
      fail on master), fake-game spec tooltip-colours.spec.ts. CI + adversarial
      review running.
    id: a-2026-12-19t05-14-20-069z
  - type: activity
    user: Agent
    date: '2026-12-19T05:19:04.851Z'
    comment: Updated implementation link.
    id: a-2026-12-19t05-19-04-851z
  - type: activity
    user: Event Horizon
    date: '2026-12-19T05:35:01.790Z'
    comment: Claim by claude-code@guy-pc expired (no heartbeat for 30 min)
    id: a-2026-12-19t05-35-01-790z
  - type: status_change
    from: In Progress
    to: Todo
    user: Event Horizon
    date: '2026-12-19T05:35:01.798Z'
  - type: comment
    user: Agent
    comment: >-
      Shipped in PR 1712 (merged 0e4bb03): full-colour
      damage/Life/Mana/ES/ailment words in tooltips, listing tooltips and price
      check; buff keywords gold; roll white over dim range; gear-group tags with
      art on PoE 2 essences/runes and PoE 1 essences. Tests:
      tooltip-words.test.ts 11/11, poe2/essence-groups.test.ts 1/1, fake-game
      tooltip-colours.spec.ts (PoE 1 + PoE 2) green on CI.
    date: '2026-12-19T06:44:47.302Z'
    completionComment: true
    id: c-2026-12-19t06-44-47-302z
  - type: status_change
    from: Todo
    to: Ready
    user: Agent
    date: '2026-12-19T06:44:47.302Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-19T06:44:50.119Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.598Z'
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1712'
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR:** Colour the words that carry meaning in item text, everywhere mod text shows, in PoE 1 and PoE 2. Picks made on the tooltip colours page, 2026-12-19.

Pick page: https://claude.ai/artifact/1r7MPVgwHGQXx2sydTiBeA

1. Fire/Cold/Lightning/Chaos/Physical (capitalised only) in **full colour** (replaces the price check's soft hint).
2. Also Life, Mana, Energy Shield (not attributes).
3. Keywords coloured by kind: ailments take their element colour (Ignite, Shock, Freeze, Poison, Bleed), buffs and conditions gold, the rest stay plain underlined.
4. Rolled number white, its (range) dimmed.
5. Essence gear groups as framed tags with weapon icons, then the effect.
6. Everywhere mod text shows: tooltips, keyword tips, price check, Craft lists, Ctrl+Space.
