---
id: WOKEPOET-1076
title: >-
  Tooltips: colour damage types, Life/Mana/ES, keywords by kind, rolls, essence
  gear groups
status: Todo
priority: Medium
effort: L
assignee: unassigned
tags: []
createdBy: Agent
updatedBy: Event Horizon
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
needsAction: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1712'
---
> **TL;DR:** Colour the words that carry meaning in item text, everywhere mod text shows, in PoE 1 and PoE 2. Picks made on the tooltip colours page, 2026-12-19.

Pick page: https://claude.ai/artifact/1r7MPVgwHGQXx2sydTiBeA

1. Fire/Cold/Lightning/Chaos/Physical (capitalised only) in **full colour** (replaces the price check's soft hint).
2. Also Life, Mana, Energy Shield (not attributes).
3. Keywords coloured by kind: ailments take their element colour (Ignite, Shock, Freeze, Poison, Bleed), buffs and conditions gold, the rest stay plain underlined.
4. Rolled number white, its (range) dimmed.
5. Essence gear groups as framed tags with weapon icons, then the effect.
6. Everywhere mod text shows: tooltips, keyword tips, price check, Craft lists, Ctrl+Space.
