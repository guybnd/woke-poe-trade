---
id: WOKEPOET-880
title: Replace other PoE tools' data with our own builds
status: Done
priority: None
effort: L
assignee: unassigned
tags:
  - legal
  - data
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-02T05:12:00.715Z'
    comment: Created ticket.
    id: a-2026-12-02t05-12-00-715z
  - type: status_change
    from: In Progress
    to: Done
    user: Agent
    date: '2026-12-02T09:04:43.618Z'
subtasks:
  - WOKEPOET-881
  - WOKEPOET-882
  - WOKEPOET-883
  - WOKEPOET-884
  - WOKEPOET-885
needsAction: null
---
Guy (2026-12-02): "lets ticket all this and start doing it with robust testing to ensure we make it through the other side cleanly".

Replace data we take from other PoE tools/sites where RePoE (game-file export, MIT) or the game files have the same thing. Keep: poedb map mod bonuses/beasts/pantheon, divicards, Prohibited Library, wiki drop sources/vaults, PoB uniques, exile-leveling/Exile-UI routes, NeverSink.

Testing rule for every swap: a diff test that builds the new file and compares it with the current shipped one; every difference is either fixed or listed as accepted in the test with a reason. Both games where the data exists in both. Notices/Credits updated when a source drops out.
