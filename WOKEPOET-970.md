---
id: WOKEPOET-970
title: 'PoE 2: unique hover showed a Runemastered base''s price'
status: Released
priority: None
effort: None
assignee: unassigned
tags:
  - poe2
  - bug
createdBy: Agent
updatedBy: Guy
history:
  - type: activity
    user: Agent
    date: '2026-12-12T15:28:55.099Z'
    comment: Created ticket.
    id: a-2026-12-12t15-28-55-099z
  - type: activity
    user: Agent
    date: '2026-12-12T15:39:58.949Z'
    comment: Updated implementation link.
    id: a-2026-12-12t15-39-58-949z
  - type: comment
    user: Agent
    comment: >-
      PR 1513 merged: PoE 2 name-only unique prices (hover, Ctrl+Space, Net
      worth, Boss runs, builds, card rewards) skip Runemastered/Runeforged rows
      unless they're the only ones.
    date: '2026-12-12T15:40:01.959Z'
    completionComment: true
    id: c-2026-12-12t15-40-01-959z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-12T15:40:01.959Z'
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-12T15:40:04.166Z'
  - type: status_change
    from: Done
    to: Released
    user: Guy
    date: '2026-12-17T15:45:04.831Z'
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1513'
needsAction: null
reviewState: null
version: '0000'
releasedAt: '2026-12-17T15:45:01.273Z'
releaseDocPath: release-notes/0000
---
Constricting Command's hover read "5.3 each, Runemastered Viper Cap". poe.ninja lists some 1.0 uniques per base; a name-only lookup took the first (runic) row. Fix: runic-base rows go last in itemRows. PR https://github.com/guybnd/woke-poe-trade/pull/1513
