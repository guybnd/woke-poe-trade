---
id: WOKEPOET-880
title: Replace other PoE tools' data with our own builds
status: Todo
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
  - type: comment
    user: Agent
    comment: >-
      Reopened with new children 886-892 (own game-file extraction; goal:
      feature-complete PoE 1 systems with no third-party data). Outside data
      stays, labelled: poe.ninja prices and icons, divicards, wiki drops and
      vaults, Viscera, NeverSink tiers, patrons. Owner: thread "Audit licences
      and plan dropping the fork".
    date: '2026-12-02T12:24:57.230Z'
    selfAttested: true
    id: c-2026-12-02t12-24-57-230z
  - type: status_change
    from: Done
    to: In Progress
    user: Agent
    date: '2026-12-02T12:24:57.634Z'
  - type: comment
    user: Agent
    comment: 'Board cleanup: no Worker on it; child WOKEPOET-890 partly shipped.'
    date: '2026-12-21T16:09:21.679Z'
    id: c-2026-12-21t16-09-21-679z
  - type: status_change
    from: In Progress
    to: Todo
    user: Agent
    date: '2026-12-21T16:09:21.680Z'
subtasks:
  - WOKEPOET-881
  - WOKEPOET-882
  - WOKEPOET-883
  - WOKEPOET-884
  - WOKEPOET-885
  - WOKEPOET-886
  - WOKEPOET-887
  - WOKEPOET-888
  - WOKEPOET-889
  - WOKEPOET-890
  - WOKEPOET-891
  - WOKEPOET-892
needsAction: null
---
Guy (2026-12-02): "lets ticket all this and start doing it with robust testing to ensure we make it through the other side cleanly".

Replace data we take from other PoE tools/sites where RePoE (game-file export, MIT) or the game files have the same thing. Keep: poedb map mod bonuses/beasts/pantheon, divicards, Prohibited Library, wiki drop sources/vaults, PoB uniques, exile-leveling/Exile-UI routes, NeverSink.

Testing rule for every swap: a diff test that builds the new file and compares it with the current shipped one; every difference is either fixed or listed as accepted in the test with a reason. Both games where the data exists in both. Notices/Credits updated when a source drops out.
