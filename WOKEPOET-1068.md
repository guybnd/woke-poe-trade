---
id: WOKEPOET-1068
title: >-
  Craft: jewel mods and Delirium (odds unknown, PoE 1 jewels, Liquid Emotions,
  Anoint/Instil)
status: Released
priority: None
effort: L
assignee: unassigned
tags:
  - feature
createdBy: Agent
updatedBy: You
history:
  - type: activity
    user: Agent
    date: '2026-12-18T14:06:33.950Z'
    comment: Created ticket.
    id: a-2026-12-18t14-06-33-950z
  - type: activity
    user: Agent
    date: '2026-12-18T15:12:47.759Z'
    comment: Updated implementation link.
    id: a-2026-12-18t15-12-47-759z
  - type: comment
    user: Agent
    comment: >-
      Shipped in four PRs, each tested in PoE 1 and PoE 2 with a Proof section:
      #1699 odds unknown on unweighted gear (PoE 2 jewels, flasks, charms);
      #1700 PoE 1 jewels + abyss jewels and a Jewels type-menu group; #1702
      Liquid Emotions list on PoE 2 rare jewels (hold one to swap a random mod
      for its crafted one); #1703 Anoint (PoE 1 oils) / Instil (PoE 2 emotions)
      row on amulets. Open, unverified in game: which of Contempt's/Ferocity's
      two mods the game adds; whether emotion removal only picks mods that leave
      room; PoE 2 amulets with two instils (instilling replaces both). Cluster
      jewels not picked.
    date: '2026-12-18T15:12:55.083Z'
    completionComment: true
    id: c-2026-12-18t15-12-55-083z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-18T15:12:55.083Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-18T15:12:56.749Z'
  - type: status_change
    from: Done
    to: Released
    user: You
    date: '2026-12-21T16:14:02.707Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1703'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-21T16:14:01.751Z'
releaseDocPath: release-notes/0000
---
> **TL;DR** Alt + C Craft was missing jewel mods and Delirium. Guy picked on the Craft jewels pick page (https://claude.ai/artifact/LPm2nLJhRgWk5KyrLpwbzR): odds = A, poe1jewels = A, liquids = A2 (a list), instil = A; cluster jewels skipped. Built as four PRs.

1. Odds unknown on gear with no spawn weights (PoE 2 jewels, flasks, charms, some weapons): PR https://github.com/guybnd/woke-poe-trade/pull/1699 (merged).
2. PoE 1 jewels and abyss jewels in Craft, a Jewels group in the type menu (branch craft-poe1-jewels).
3. Liquid Emotions list under a PoE 2 rare jewel's card; hold one to swap a random mod for its crafted one (branch craft-liquid-emotions).
4. Anoint (PoE 1, oils) / Instil (PoE 2, emotions) row on amulets (branch craft-instil).

Every PR works in PoE 1 and PoE 2 and carries a ## Proof section.
