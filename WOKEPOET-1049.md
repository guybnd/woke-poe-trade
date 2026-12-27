---
id: WOKEPOET-1049
title: 'Chancing bases: Heavy Belt and Leather Belt fall under the 2 div average'
status: Done
priority: Medium
effort: S
assignee: unassigned
tags:
  - loot-filter
createdBy: Agent
updatedBy: Agent
history:
  - type: activity
    user: Agent
    date: '2026-12-17T08:06:26.649Z'
    comment: Created ticket.
    id: a-2026-12-17t08-06-26-649z
  - type: comment
    user: Agent
    comment: >-
      Add a second trigger (any unique on the base worth ≥ 100 div) so Heavy and
      Leather Belt show again? A = yes (recommended), B = keep average only, C =
      lower the line to 0.25 div.
    date: '2026-12-17T08:06:29.342Z'
    id: c-2026-12-17t08-06-29-342z
  - type: swimlane_change
    swimlane: require-input
    action: set
    user: Agent
    date: '2026-12-17T08:06:29.342Z'
    comment: >-
      Add a second trigger (any unique on the base worth ≥ 100 div) so Heavy and
      Leather Belt show again? A = yes (recommended), B = keep average only, C =
      lower the line to 0.25 div.
  - type: comment
    user: Agent
    comment: >-
      Mocked on the pick page (section 5):
      https://claude.ai/artifact/DyJD2QXb1ehWoW2XgTR1e1. Chancing page rows +
      ground labels for A second 100 div trigger with crown chip (recommended),
      B average only (tick by hand under the line), C line 0.25 div (24 bases).
      Numbers from the day-1 probe. PoE 2 bases not checked for a 100 div
      unique.
    date: '2026-12-20T01:20:24.960Z'
    selfAttested: true
    id: c-2026-12-20t01-20-24-960z
  - type: activity
    user: Agent
    date: '2026-12-21T16:07:06.205Z'
    comment: >-
      Asked the user: Heavy Belt and Leather Belt no longer show as chancing
      bases. Add a second trigger: show a base when any unique on it is worth
      100 div or more?
    id: a-2026-12-21t16-07-06-205z
  - type: activity
    user: User
    date: '2026-12-21T16:20:49.666Z'
    comment: >-
      Answered "Heavy Belt and Leather Belt no longer show as chancing bases.
      Add a second trigger: show a base when any unique on it is worth 100 div
      or more?": A: 100 div trigger
    id: a-2026-12-21t16-20-49-666z
  - type: activity
    user: Agent
    date: '2026-12-21T16:20:57.991Z'
    comment: Updated description.
    id: a-2026-12-21t16-20-57-991z
  - type: activity
    user: Agent
    date: '2026-12-21T16:20:58.844Z'
    comment: >-
      No longer waiting on the user: User picked A: add the 100 div unique
      trigger.
    id: a-2026-12-21t16-20-58-844z
  - type: status_change
    from: Require Input
    to: Todo
    user: Agent
    date: '2026-12-21T16:20:58.844Z'
  - type: activity
    user: Agent
    date: '2026-12-21T16:21:04.230Z'
    comment: >-
      Created worktree for branch
      flux/WOKEPOET-1049-chancing-bases-heavy-belt-and-leather-belt-fall-under-the-2-
    event: worktree-created
    id: a-2026-12-21t16-21-04-230z
  - type: agent_session
    sessionId: 50207e2e-26dc-4b76-90af-0d0b37bfe713
    startedAt: '2026-12-21T16:21:02.500Z'
    status: cancelled
    progress: []
    user: Claude Code
    date: '2026-12-21T16:21:02.500Z'
    enginePid: 1317486
    outcome: Session abandoned (engine restarted).
    endedAt: '2026-12-21T16:36:56.221Z'
    originalProgressCount: 0
  - type: activity
    user: Agent
    date: '2026-12-21T16:21:55.521Z'
    comment: Updated description. Changed effort to S. Changed type to feature.
    id: a-2026-12-21t16-21-55-521z
  - type: status_change
    from: Todo
    to: In Progress
    user: Agent
    date: '2026-12-21T16:21:55.612Z'
  - type: activity
    user: Agent
    date: '2026-12-21T16:21:56.087Z'
    comment: >-
      Milestone: planned. Short plan written into the ticket body (size S, no
      approval gate).
    id: a-2026-12-21t16-21-56-087z
  - type: activity
    user: Agent
    date: '2026-12-21T16:26:28.406Z'
    comment: >-
      Milestone: built. Committed; chancing unit tests + news test 33/33 and
      loot-filter-chancing fake-game spec 3/3 (PoE 1 and PoE 2) pass locally.
    id: a-2026-12-21t16-26-28-406z
  - type: comment
    user: Orchestrator
    date: '2026-12-21T16:36:56.298Z'
    comment: >-
      Engine note (not from the user): the EventHorizon engine restarted while
      your turn was running, which cut the turn off mid-step. Work out where you
      were (git status and git log in your worktree, the ticket's milestone and
      your last notes), then continue. Check runs you queued with run_checks
      survive a restart and still resume you with their result; if you are
      unsure one was queued, call run_checks again (it will not queue a
      duplicate).
    id: c-2026-12-21t16-36-56-298z
  - type: activity
    user: Agent
    date: '2026-12-21T16:36:56.423Z'
    comment: The engine restarted mid-turn; resumed the Worker where it left off.
    id: a-2026-12-21t16-36-56-423z
  - type: comment
    user: Orchestrator
    date: '2026-12-21T16:41:10.159Z'
    comment: >-
      Engine note (not from the user): the EventHorizon engine restarted while
      your turn was running, which cut the turn off mid-step. Work out where you
      were (git status and git log in your worktree, the ticket's milestone and
      your last notes), then continue. Check runs you queued with run_checks
      survive a restart and still resume you with their result; if you are
      unsure one was queued, call run_checks again (it will not queue a
      duplicate).
    id: c-2026-12-21t16-41-10-159z
  - type: activity
    user: Agent
    date: '2026-12-21T16:41:10.357Z'
    comment: The engine restarted mid-turn; resumed the Worker where it left off.
    id: a-2026-12-21t16-41-10-357z
  - type: activity
    user: Agent
    date: '2026-12-21T16:44:50.055Z'
    comment: >-
      Milestone: verified. Lint, vue-tsc, typecheck:test pass. Full vitest:
      10165 passed, 1 help-text length failure, fixed; rerun of filter/help/news
      tests 3541 passed. e2e loot-filter-chancing.spec.ts 3/3 (PoE 1 + PoE 2).
    id: a-2026-12-21t16-44-50-055z
  - type: comment
    user: Agent
    comment: >-
      **Heavy Belt and Leather Belt show as chancing bases again** while any one
      unique on them is worth 100 div or more. The number is editable on the
      Chancing bases page. Crowned bases get a "100 div+" crown chip on the page
      and a **gold border, yellow map icon and beam** on the ground (the others
      stay green).


      Checked in PoE 1 and PoE 2 with unit tests and the fake game. Not checked
      in the real game.


      - **I couldn't open the mock**, so the ground look (gold border) is my
      choice. Compare it with pick page section 5.

      - In PoE 2 the 100 div rule rarely adds a base at the default 2 div line,
      because each unique counts the same there; it mostly just adds the crown.

      - The board has no check command set, so I ran lint, type checks and tests
      myself.
    date: '2026-12-21T16:44:55.939Z'
    completionComment: true
    completion:
      changedFiles:
        - renderer/src/web/woke/loot-filter/chancing.ts
        - renderer/src/web/woke/loot-filter/ChancingTab.vue
        - renderer/src/web/woke/loot-filter/compose.ts
        - renderer/src/web/woke/loot-filter/presets.ts
        - renderer/src/web/woke/tab-bar/goto-targets.ts
        - renderer/src/web/woke/tab-bar/news/WOKEPOET-1049-chancing-chase.ts
        - release-notes/WOKEPOET-1049-chancing-chase.md
        - renderer/test/woke/filter-chancing.test.ts
        - renderer/test/woke/poe2/loot-filter-chancing.test.ts
        - testing/e2e/loot-filter-chancing.spec.ts
      residualRisk: >-
        Ground look not compared with the pick page mock (not accessible from
        the session).
      docsUpdated:
        - release-notes/WOKEPOET-1049-chancing-chase.md
        - What's new line
      afterMerge: []
      followups: []
    id: c-2026-12-21t16-44-55-939z
  - type: activity
    user: Agent
    comment: >-
      ⚠️ PR creation failed: Command failed: gh pr create --title Chancing
      bases: Heavy Belt and Leather Belt fall under the 2 div average --body
      <!-- flux:WOKEPOET-1049 -->

      ### Chancing bases: Heavy Belt and Leather Belt fall under the 2 div
      average


      > **TL;DR:** With the average rule at 2 div, Heavy Belt and Leather Belt
      no longer show as chancing bases. User decided (2026-12-21): add a second
      trigger, any chanceable unique worth 100 div or more.


      Follow-up to WOKEPOET-1045 (PR 1664).


      ## Acceptance criteria

      - A base shows when its average is over the line OR any unique a Chance
      Orb can make on it is worth at least 100 div (default).

      - With day-1 prices, Heavy Belt and Leather Belt show again.

      - The chancing page row and the ground label show which trigger matched
      (crown chip).

      - Works in PoE 1 and PoE 2.


      ## Plan

      - `loot-filter/chancing.ts`: `CHASE_DIV = 100`, `isChase`,
      `chancingQualifies`; crown bases get their own rule (tier `chase`, gold
      border and yellow minimap icon).

      - `presets.ts`: `chancing.chase` (div, default 100), editabl


      ---

      Ticket: WOKEPOET-1049 --head
      flux/WOKEPOET-1049-chancing-bases-heavy-belt-and-leather-belt-fall-under-the-2-

      Warning: 3 uncommitted changes

      pull request create failed: GraphQL: guybnd does not have the correct
      permissions to execute `CreatePullRequest` (createPullRequest)

      . Push the branch / commit work manually.
    date: '2026-12-21T16:45:02.360Z'
    id: a-2026-12-21t16-45-02-360z
  - type: status_change
    from: In Progress
    to: Ready
    user: Agent
    date: '2026-12-21T16:45:02.360Z'
  - type: activity
    user: Agent
    date: '2026-12-21T16:45:46.287Z'
    comment: Updated implementation link.
    id: a-2026-12-21t16-45-46-287z
  - type: activity
    user: Agent
    date: '2026-12-21T16:45:47.056Z'
    comment: >-
      PR https://github.com/guybnd/woke-poe-trade/pull/1792 opened for branch
      flux/WOKEPOET-1049-…; the user merges (Worker must not). On CI failure or
      review comments, fix on the same branch and push.
    id: a-2026-12-21t16-45-47-056z
  - type: comment
    user: Agent
    date: '2026-12-27T23:07:58.879Z'
    comment: >-
      Board check 28 Dec 2026. Shipped in 2.0.2, with the line at 50 div instead
      of 100 (you can change the number): Heavy Belt and Leather Belt show
      again. PR 1792 for the old app was closed.
    completionComment: true
    id: c-2026-12-27t23-07-58-879z
  - type: status_change
    from: Ready
    to: Done
    user: Agent
    date: '2026-12-27T23:07:58.885Z'
  - type: activity
    user: Agent
    date: '2026-12-27T23:08:28.953Z'
    comment: >-
      Worktree removed: the ticket is ready or finished. It is made again when
      work goes on.
    id: a-2026-12-27t23-08-28-953z
swimlane: null
needsAction: null
promptReraised: 'require-input:Require Input'
prompt: null
promptAnswer:
  ask: >-
    Heavy Belt and Leather Belt no longer show as chancing bases. Add a second
    trigger: show a base when any unique on it is worth 100 div or more?
  choice: 'A: 100 div trigger'
  at: '2026-12-21T16:20:49.666Z'
  passive: false
  route: orchestrator
  message: >-
    The user answered the prompt on WOKEPOET-1049 ("Heavy Belt and Leather Belt
    no longer show as chancing bases. Add a second trigger: show a base when any
    unique on it is worth 100 div or more?"): A: 100 div trigger. Act on it.
operatorSpendBaseUSD: 0
operator:
  sessionId: 50207e2e-26dc-4b76-90af-0d0b37bfe713
  framework: claude
  startedAt: '2026-12-21T16:21:02.561Z'
branch: >-
  flux/WOKEPOET-1049-chancing-bases-heavy-belt-and-leather-belt-fall-under-the-2-
baselineCommit: b572759cb8e423ed9b0a357faaa8e07c97e7903d
type: feature
milestone:
  name: verified
  evidence: >-
    Lint, vue-tsc, typecheck:test pass. Full vitest: 10165 passed, 1 help-text
    length failure, fixed; rerun of filter/help/news tests 3541 passed. e2e
    loot-filter-chancing.spec.ts 3/3 (PoE 1 + PoE 2).
  at: '2026-12-21T16:44:50.055Z'
afterMerge: null
implementationLink: 'https://github.com/guybnd/woke-poe-trade/pull/1792'
tokenMetadata:
  inputTokens: 3837319
  outputTokens: 24767
  costUSD: 1.174138
  costIsEstimated: true
  cacheReadTokens: 3698125
  cacheCreationTokens: 139134
reviewState: null
turnHanded: landed
---
> **TL;DR:** With the average rule at 2 div, Heavy Belt and Leather Belt no longer show as chancing bases. User decided (2026-12-21): add a second trigger, any chanceable unique worth 100 div or more.

Follow-up to WOKEPOET-1045 (PR 1664).

## Acceptance criteria
- A base shows when its average is over the line OR any unique a Chance Orb can make on it is worth at least 100 div (default).
- With day-1 prices, Heavy Belt and Leather Belt show again.
- The chancing page row and the ground label show which trigger matched (crown chip).
- Works in PoE 1 and PoE 2.

## Plan
- `loot-filter/chancing.ts`: `CHASE_DIV = 100`, `isChase`, `chancingQualifies`; crown bases get their own rule (tier `chase`, gold border and yellow minimap icon).
- `presets.ts`: `chancing.chase` (div, default 100), editable on the page.
- `ChancingTab.vue`: second number box, crown chip on rows.
- `compose.ts`: pass the chase line.
- Tests (unit both games, fake-game spec), What's new line, release note.
