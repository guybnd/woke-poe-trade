---
name: "woke-bug-hunt"
description: "Run a whole-app or one-area bug hunt or audit on woke-poe-trade: split by area, fix the sure bugs in one batch PR, put design questions on a pick page. Use for bug hunts, UX, consistency, duplication or assumptions audits."
---

# Bug hunt or audit

Guy asks for these often ("Hunt down 50+ bugs", UX consistency, duplicated code, risky assumptions, tooltips, strictness). The method below is what worked; Guy's request for a hunt is the go-ahead for subagents.

## Scope

- Audit what every user gets: a fresh default profile, never Guy's saved settings.
- If Guy asks for an independent review, don't build on earlier audits.
- Split into areas, for example: Net worth, price check, sessions, maps, shell and settings, tools, core/parser/main, UI views, loot filter.

## Hunt

1. One hunter per area. Each reports findings with file:line, a concrete repro (input, state, wrong result) and a confidence. Real data over toy data.
2. Subagent worktrees can start on an old commit: tell each to reset onto current master first. Subagents can't write report files in cloud; relay their reports yourself.
3. Write the merged list to a scratch folder (`<scratch>/<hunt-name>/bug-list.md`) and attach it to the report.

## Sort every finding into one of three

- **Sure bug**: fix it. No question to Guy.
- **Design question**: goes on a pick page (`poetools-pick-page`), one row per question with a recommendation.
- **Unverified** (can't prove right or wrong, e.g. what the game or an API really sends): list it as open in the reply and memory until Guy confirms. Never explain it away.

## Fix

- Fixers per area, all on one branch, one batch PR. A separate adversarial reviewer per batch, plus a final review of follow-ups.
- Ship with `woke-ship-pr`. Long PRs conflict every round on `news.ts` while other threads merge: once green, ask the coordinator to hold merges.
- Build Guy's picks in a follow-up PR only after he says build.

## Report

- One line: found N, fixed M in the PR (link), K picks waiting (link). TL;DR of what he must decide.
- Save a memory file for the hunt: counts, PR, picks link, what's still open.