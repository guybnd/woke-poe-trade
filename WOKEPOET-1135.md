---
id: WOKEPOET-1135
title: 'Price check redesign: god-tier UI/UX proposal (pick page)'
status: Proposed
priority: Medium
effort: M
assignee: unassigned
tags:
  - price-check
  - ui
  - design
createdBy: Agent
updatedBy: Agent
type: spike
history:
  - type: activity
    user: Agent
    date: '2026-12-21T16:12:03.500Z'
    comment: Created ticket.
    id: a-2026-12-21t16-12-03-500z
  - type: activity
    user: Agent
    date: '2026-12-21T16:12:03.574Z'
    comment: >-
      Asked the user: Where should WOKEPOET-1135 go: Price check redesign:
      god-tier UI/UX proposal (pick page)?
    id: a-2026-12-21t16-12-03-574z
  - type: activity
    user: User
    date: '2026-12-21T16:12:13.873Z'
    comment: >-
      Answered "Where should WOKEPOET-1135 go: Price check redesign: god-tier
      UI/UX proposal (pick page)?": Start now.
    id: a-2026-12-21t16-12-13-873z
  - type: activity
    user: Agent
    date: '2026-12-21T16:12:16.604Z'
    comment: >-
      Created worktree for branch
      flux/WOKEPOET-1135-price-check-redesign-god-tier-ui-ux-proposal-pick-page
    event: worktree-created
    id: a-2026-12-21t16-12-16-604z
  - type: agent_session
    sessionId: 9de577b5-df09-43a0-a364-7dcfa4818871
    startedAt: '2026-12-21T16:12:13.940Z'
    status: waiting-input
    progress:
      - timestamp: '2026-12-21T16:12:18.828Z'
        message: Reading WOKEPOET-1135
        type: tool
        data:
          toolName: mcp__event-horizon__get_ticket
          parameters:
            ticketId: WOKEPOET-1135
      - timestamp: '2026-12-21T16:12:18.952Z'
        message: Checking the laws
        type: tool
        data:
          toolName: mcp__event-horizon__laws
          parameters:
            action: list
      - timestamp: '2026-12-21T16:12:23.494Z'
        message: Reading its instructions
        type: tool
        data:
          toolName: mcp__event-horizon__read_skill
          parameters:
            module: artifacts
      - timestamp: '2026-12-21T16:12:24.658Z'
        message: >-
          Running: cd /home/guy/work/.eh-worktrees/woke-poe-trade-WOKEPOET-1135;
          ls renderer/src/we...
        type: tool
        data:
          toolName: Bash
          parameters:
            command: >-
              cd /home/guy/work/.eh-worktrees/woke-poe-trade-WOKEPOET-1135; ls
              renderer/src/web/price-check testing testing/e2e | head -120; grep
              -ril "price.check" testing/e2e --include=*.spec.ts | head -30; ls
              .docs/design/screens 2>/dev/null; ls testing/e2e/*shot*
              testing/*shot* scripts 2>/dev/null | head -60
            description: 'List price check source, e2e specs and screenshot tooling'
      - timestamp: '2026-12-21T16:12:29.093Z'
        message: >-
          Running: cd /home/guy/work/.eh-worktrees/woke-poe-trade-WOKEPOET-1135;
          cd renderer/src/we...
        type: tool
        data:
          toolName: Bash
          parameters:
            command: >-
              cd /home/guy/work/.eh-worktrees/woke-poe-trade-WOKEPOET-1135; cd
              renderer/src/web/price-check; wc -l *.vue filters/*.vue
              trade/*.vue related-items/*.vue price-prediction/*.vue
              2>/dev/null; cd
              /home/guy/work/.eh-worktrees/woke-poe-trade-WOKEPOET-1135/testing;
              sed -n 1,80p e2e/poe2-price-check.spec.ts; grep -n
              "shot\|screenshot" e2e/landing-shots.spec.ts | head; ls fixtures |
              head; pgrep -af PathOfExile | head -2; ls node_modules
              ../renderer/node_modules ../main/node_modules 2>/dev/null | head
              -5
            description: Survey price check files and fake-game screenshot setup
      - timestamp: '2026-12-21T16:12:31.823Z'
        message: >-
          Running: cd /home/guy/work/.eh-worktrees/woke-poe-trade-WOKEPOET-1135;
          cd renderer/src/we...
        type: info
      - timestamp: '2026-12-21T16:12:40.163Z'
        message: >-
          Running: mkdir -p /tmp/wp1135 && cat > /tmp/wp1135/plan.html <<'EOF'
          <!doctype html><html...
        type: tool
        data:
          toolName: Bash
          parameters:
            command: >-
              mkdir -p /tmp/wp1135 && cat > /tmp/wp1135/plan.html <<'EOF'

              <!doctype html><html lang="en"><head><meta charset="utf-8"><meta
              name="viewport" content="width=device-width,
              initial-scale=1"><title>WOKEPOET-1135 plan: price check
              redesign</title>

              <style>

              body{margin:0 auto;max-width:760px;padding:24px 18px
              48px;font:14px/1.55
              Inter,system-ui,sans-serif;background:#eceef1;color:#1d2127}

              h1{font-size:21px;margin:0 0 6px}h2{font-size:15px;margin:26px 0
              8px}

              .card{background:#fff;border:1px solid
              #d3d7dd;border-radius:8px;padding:12px 14px;margin:8px 0}

              .card
              b{display:block}.sub{color:#626a75;font-size:12.5px}button{font:inherit;padding:6px
              12px;margin:4px 6px 0 0}

              li{margin:3px 0}

              </style></head><body>

              <h1>Price check redesign: how I'll make the proposal</h1>

              <p>You get <b>one pick page</b> with today's price check and three
              redesigns. <b>No app code changes</b> until you pick.</p>

              <h2>Steps</h2>

              <ol>

              <li><b>Capture today</b> in the fake game, PoE 1 and PoE 2: rare
              with mods, unique, currency, gem, map.</li>

              <li><b>List the pain points</b> from those screens and the code:
              what you read first, density, mod filter toggles, listings table,
              toolbar, tooltips.</li>

              <li><b>Mock three directions</b> in the game look with the same
              real items, one recommended, each with its downside.</li>

              <li><b>Check the page</b>: every pick button and comment box
              saves, then screenshot it and compare with the real screens.</li>

              </ol>

              <h2>Directions I'll start from</h2>

              <div class="card"><b>A. Price first</b>A large price and
              confidence line on top; mods and listings below it, quieter.</div>

              <div class="card"><b>B. Side by side</b>Mod filters on the left,
              listings on the right, so both show without scrolling.</div>

              <div class="card"><b>C. Glance, then open</b>A small card with
              price and the key mods; one key or click opens the full
              view.</div>

              <p class="sub">The captures may change these. Each keeps item
              tooltips on every item and listing row, and adds no work to
              startup or to a price check.</p>

              <h2>One thing to settle now</h2>

              <div data-eh-decision data-eh-question="May a redesign be wider
              than today's price check window?" data-eh-default="Yes, if it
              earns it" class="card">

              <b>May a redesign be wider than today's price check window?</b>

              <button data-eh-opt>Yes, if it earns it</button><button
              data-eh-opt>No, same width</button></div>

              <h2>Risks</h2>

              <ul><li>Fake-game screens use fixture prices and listings, not the
              live market.</li><li>Older ticket WOKEPOET-503 covered only the
              price check toolbar; the new page covers the toolbar
              too.</li></ul>

              <p class="sub">Files read, not changed:
              renderer/src/web/price-check, testing/e2e, testing/fixtures.</p>

              </body></html>

              EOF
            description: Write the short plan page
      - timestamp: '2026-12-21T16:12:40.706Z'
        message: Preparing artifact
        type: tool
        data:
          toolName: mcp__event-horizon__publish_artifact
          parameters:
            ticketId: WOKEPOET-1135
            htmlPath: /tmp/wp1135/plan.html
            title: 'Plan: price check redesign proposal'
      - timestamp: '2026-12-21T16:12:46.823Z'
        message: Working
        type: info
      - timestamp: '2026-12-21T16:12:47.604Z'
        message: Asking you
        type: tool
        data:
          toolName: mcp__event-horizon__raise_prompt
          parameters:
            ticketId: WOKEPOET-1135
            kind: plan
            ask: Go ahead with the price check redesign proposal as planned?
            why: >-
              You asked for a proposal; no app code changes until you pick a
              direction.
            tldr: >-
              I'll capture today's price check in PoE 1 and PoE 2, then give you
              one pick page with three redesigns: price first, side by side, and
              a small glance card. One of them may be wider than today's window
              unless you say no.
            recommendation: Approve.
            options:
              - Approve
              - 'Approve, but keep today''s width'
              - Change the plan
            artifact:
              ticketId: WOKEPOET-1135
              rev: 1
      - timestamp: '2026-12-21T16:12:49.050Z'
        message: >-
          I published a short plan for the price check redesign proposal and
          asked you to approve it on the ticket. I'm stopping here until you
          answer, and no app code has changed.
    user: Claude Code
    date: '2026-12-21T16:12:13.940Z'
    enginePid: 626049
    outcome: Claude Code paused — waiting for user input.
    originalProgressCount: 11
    finalMessage: >-
      I published a short plan for the price check redesign proposal and asked
      you to approve it on the ticket. I'm stopping here until you answer, and
      no app code has changed.
  - type: activity
    user: Agent
    comment: >-
      Published artifact revision 1 — Plan: price check redesign proposal (2,619
      bytes).
    date: '2026-12-21T16:12:43.159Z'
    id: a-2026-12-21t16-12-43-159z
  - type: activity
    user: Agent
    date: '2026-12-21T16:12:45.765Z'
    comment: 'Milestone: planned. Plan page rev 1 published; waiting for Guy''s approval.'
    id: a-2026-12-21t16-12-45-765z
  - type: activity
    user: Agent
    date: '2026-12-21T16:12:47.610Z'
    comment: >-
      Asked the user: Go ahead with the price check redesign proposal as
      planned?
    id: a-2026-12-21t16-12-47-610z
  - type: status_change
    from: Todo
    to: Proposed
    user: Agent
    date: '2026-12-21T16:12:47.610Z'
  - type: activity
    user: User
    date: '2026-12-21T16:13:38.196Z'
    comment: >-
      Answered "Go ahead with the price check redesign proposal as planned?":
      Approve
    id: a-2026-12-21t16-13-38-196z
  - type: comment
    user: Orchestrator
    date: '2026-12-21T16:13:38.224Z'
    comment: >-
      Message from the Overseer:


      The user answered the prompt on WOKEPOET-1135 ("Go ahead with the price
      check redesign proposal as planned?"): Approve. Act on it.
    id: c-2026-12-21t16-13-38-224z
  - type: comment
    user: Orchestrator
    date: '2026-12-21T16:18:50.080Z'
    comment: >-
      Engine note (not from the user): the EventHorizon engine restarted while
      your turn was running, which cut the turn off mid-step. Work out where you
      were (git status and git log in your worktree, the ticket's milestone and
      your last notes), then continue. Check runs you queued with run_checks
      survive a restart and still resume you with their result; if you are
      unsure one was queued, call run_checks again (it will not queue a
      duplicate).
    id: c-2026-12-21t16-18-50-080z
  - type: activity
    user: Agent
    date: '2026-12-21T16:18:50.500Z'
    comment: The engine restarted mid-turn; resumed the Worker where it left off.
    id: a-2026-12-21t16-18-50-500z
  - type: activity
    user: Agent
    comment: >-
      Published artifact revision 2 of "redesign" — Price check redesign: pick a
      direction (399,322 bytes).
    date: '2026-12-21T16:22:38.816Z'
    id: a-2026-12-21t16-22-38-816z
  - type: activity
    user: Agent
    date: '2026-12-21T16:22:46.892Z'
    comment: >-
      Milestone: verified. Pick page "redesign" (artifact rev 2) rendered in
      Chromium at 1100px: no sideways overflow or script errors; 10 fake-game
      captures of today (PoE 1 + PoE 2) embedded.
    id: a-2026-12-21t16-22-46-892z
  - type: activity
    user: Agent
    date: '2026-12-21T16:22:49.831Z'
    comment: >-
      Asked the user: Which price check redesign do you want: prices on top,
      side by side, or a glance card?
    id: a-2026-12-21t16-22-49-831z
  - type: comment
    user: Orchestrator
    date: '2026-12-21T16:23:18.073Z'
    comment: >-
      Message from the Overseer:


      User feedback on the review page, verbatim: "im getting flashbanged". The
      page is too bright. Republish the pick page dark, with no white or light
      page or panel backgrounds and no white flash while it loads (put the dark
      background on html/body inline, before anything else renders). Follow
      .claude/pick-look.md. Keep the mocks of the in-game overlay true to how
      the app looks. Then raise the review again.
    id: c-2026-12-21t16-23-18-073z
  - type: activity
    user: Agent
    comment: >-
      Published artifact revision 3 of "redesign" — Price check redesign: pick a
      direction (dark) (399,949 bytes).
    date: '2026-12-21T16:23:46.045Z'
    id: a-2026-12-21t16-23-46-045z
  - type: activity
    user: Agent
    date: '2026-12-21T16:23:50.001Z'
    comment: >-
      Asked the user: The page is dark now. Which price check redesign do you
      want?
    id: a-2026-12-21t16-23-50-001z
  - type: comment
    user: Orchestrator
    date: '2026-12-21T16:26:50.170Z'
    comment: >-
      Message from the Overseer:


      User feedback, verbatim: "you wrote note numbrs but none of them actually
      appeared in the page, why?" The "What gets in the way today" table numbers
      problems 1–5, but none of those numbered badges appear on the "today"
      screenshots, so the user can't see where each problem is. Put the matching
      numbered badge (same blue circle) on each screenshot at the spot it
      describes. For example, 1 goes on the first listing row and gets the px
      distance. 2 goes on a two-line mod row. 3 goes on the waystone mod block.
      4 goes on the window, the currency card and the related column. 5 goes on
      the cut-off label. Draw them as an overlay layer on top of the images.
      Keep the page dark. Then reply in one line explaining why they were
      missing, and raise the review again.
    id: c-2026-12-21t16-26-50-170z
  - type: activity
    user: Agent
    comment: >-
      Published artifact revision 4 of "redesign" — Price check redesign: pick a
      direction (numbered screenshots) (401,828 bytes).
    date: '2026-12-21T16:27:41.300Z'
    id: a-2026-12-21t16-27-41-300z
  - type: activity
    user: Agent
    date: '2026-12-21T16:27:45.698Z'
    comment: >-
      Asked the user: The problem numbers are now on the screenshots. Which
      price check redesign do you want?
    id: a-2026-12-21t16-27-45-698z
prompt:
  kind: review
  ask: >-
    The problem numbers are now on the screenshots. Which price check redesign
    do you want?
  why: Nothing gets built until you pick a layout and a mod row style.
  recommendation: 'A: prices on top, same width, with one-line mod rows.'
  tldr: >-
    Numbers 1-5 now mark each problem on today's screenshots, on the same dark
    page. A puts the cheapest real listings on top, B is side by side, C is a
    small glance card.
  options:
    - 'A, one-line mods'
    - 'B, side by side'
    - 'C, glance card'
  raisedBy: operator
  raisedAt: '2026-12-21T16:27:45.698Z'
  raisedAtStatus: Proposed
  artifact:
    ticketId: WOKEPOET-1135
    rev: 4
    name: redesign
  revisedFrom:
    ask: The page is dark now. Which price check redesign do you want?
    at: '2026-12-21T16:23:50.001Z'
promptAnswer: null
operatorSpendBaseUSD: 0
operator:
  sessionId: 9de577b5-df09-43a0-a364-7dcfa4818871
  framework: claude
  startedAt: '2026-12-21T16:12:13.966Z'
branch: flux/WOKEPOET-1135-price-check-redesign-god-tier-ui-ux-proposal-pick-page
baselineCommit: b572759cb8e423ed9b0a357faaa8e07c97e7903d
artifacts:
  latest: 4
  revisions:
    - rev: 1
      createdAt: '2026-12-21T16:12:43.123Z'
      bytes: 2619
      title: 'Plan: price check redesign proposal'
      check:
        issues: []
        rendered: []
    - rev: 2
      createdAt: '2026-12-21T16:22:38.808Z'
      bytes: 399322
      title: 'Price check redesign: pick a direction'
      name: redesign
      check:
        issues: []
        rendered: []
    - rev: 3
      createdAt: '2026-12-21T16:23:46.045Z'
      bytes: 399949
      title: 'Price check redesign: pick a direction (dark)'
      note: >-
        Page is now dark, including while it loads. Mocks and screenshots
        unchanged.
      name: redesign
      check:
        issues: []
        rendered: []
    - rev: 4
      createdAt: '2026-12-21T16:27:41.299Z'
      bytes: 401828
      title: 'Price check redesign: pick a direction (numbered screenshots)'
      note: Problem numbers 1-5 are now marked on today's screenshots. Still dark.
      name: redesign
      check:
        issues: []
        rendered: []
milestone:
  name: verified
  evidence: >-
    Pick page "redesign" (artifact rev 2) rendered in Chromium at 1100px: no
    sideways overflow or script errors; 10 fake-game captures of today (PoE 1 +
    PoE 2) embedded.
  at: '2026-12-21T16:22:46.892Z'
needsAction: null
tokenMetadata:
  inputTokens: 5803574
  outputTokens: 36862
  costUSD: 1.883774
  costIsEstimated: true
  cacheReadTokens: 5606598
  cacheCreationTokens: 196894
---
> **TL;DR:** Guy: "can you look how the price check tool looks like today and propose me a new redesign that would be god tier UI UX". Design only: capture today's price check, then deliver a pick page with redesign options. No code until Guy picks.

## Scope
- Capture how the price check looks today in both games (PoE 1 and PoE 2): a few item kinds (rare with mods, unique, currency/stackable, gem, map). Use the real app or fake-game screens, not memory.
- List today's pain points: density, hierarchy, what a player needs first (the price, the confidence, the listings), the filter toggles, toolbar, tooltips, the time it takes to read.
- Propose 2–3 distinct directions (A/B/C) on a pick page (`poetools-pick-page` skill, `.claude/pick-look.md`): each a realistic mock with real items, both games, with a recommended pick and the trade-offs.
- Respect standing rules: item tooltips on every item/listing row, perf budgets, naming bans (handbook).
- Related, older and narrower: WOKEPOET-503 (Backlog) mocked the price check toolbar.

## Acceptance criteria
- [ ] Screenshots of today's price check (PoE 1 and PoE 2) are on the pick page.
- [ ] 2–3 redesign directions are mocked with real items, with a recommendation.
- [ ] The pick page has pick buttons and comment boxes, and is raised to Guy for review.
