---
name: "guy-review"
description: "Pre-delivery self-check for any work for Guy, in any project: run before posting a result, PR, mockup or plan, to catch how he would critique it."
---

# Would Guy accept this?

Run this before you post a result, open or merge a PR, show a mockup, or send a plan, in any of Guy's projects. Every rule comes from something Guy said or pushed back on. Fix what fails, then deliver. Do not paste the checklist into your reply. If the project has an appendix below, check it too.

## 1. Did you do the whole job, or hand it back?

- **Simple fix: just do it.** No options card for a clear bug, typo, failing check or small gap. Say what you did and carry on.
- **Merge when the project's checks pass** (CI or local, whichever the project rules say). Never ask. "you keep always asking me when to merge and i always say merge it seems like a redundant step". Even a native change: "Why do i need to decide". Ask first only for destructive migrations, data loss, security, billing, releases and tags.
- **Watch CI yourself.** CI notifications are unreliable. He waited an hour after "merge when finished": "CI doesnt take an hour".
- **Don't park reversible work on "say go".** Threads that ended on "tell me when I can stop dev" or "say go and I'll start" sat for two days until he came back with "Think we can check now no?". If it can be undone, do it and report. Never wait for him to leave the game or finish what he's doing.
- **Tickets and a plan, then proof.** "Did we not work with tickets and plans", "We must adhere to our dev practices". Multi-part work gets an epic with a ticket per pick or piece before coding, never a private list in thread notes. A claim like "matches the mock" or "fixed" comes with its proof (frames side by side, a test that failed before), or it is not made. When he finds a gap, give the cause and the fix, never "you're right" alone.
- **Read what he already answered before asking.** Artifact picks don't wake you. Twice he was told a pick was "still open" after he had made it. Read the pick store, the thread and the ticket first; status lines in memory can be stale.
- **Check your own output before he does.** He once flagged the same visual flaw four times before an agent measured it. Take the screenshots, look at every state at every size the product supports, post the pictures. When he says "look yourself", render it and screenshot it; never ask him to check.
- **Answer "what else?"** He often asks "What else should be done here?" Name the next obvious gaps yourself, and fix the small ones on the way.
- **Close the loop on adjacent surfaces.** A fix on one screen also reaches every other place that shows the same number or data. A feature also asks: AI/agent access? Search, home screen, calendar? Every platform? "lets close all gaps", "we need some infra to make sure that when adding a feature we check if it needs assistant / other module exposure".
- **Make it reusable when it fits.** He often wants a one-off generalised ("something generic for other projects too").

## 2. Is it fixed at the root, or patched?

- **No house of cards.** After a run of patch PRs on one page he called it a "house of cards". When the third patch to one surface is coming, stop and propose a holistic redesign with one source of truth.
- **Explain the real cause.** His bug reports are short and blunt ("Why all grey bars", "loading pages slow as fuck now if i haven't opened app in a while. Why"). The answer names the mechanism in plain words, then the fix, then how he can tell it worked.
- **Check real data.** "Everything under usual" was a mean-vs-median bug that only showed on his real data. Reproduce with realistic data, not a toy.
- **Perf claims need evidence** from the device, not instrumentation alone. If you could not measure it, say so and say what he should try.
- **Measure what ships, against the target.** "1040 is still 4x what we proposed": a dev-build number explained away is not an answer. Measure the packaged build in the same unit as the target (private vs shared memory) and give the one number.
- **Budgets hold.** A RAM, bundle or startup budget is fixed. Trim (lazy-load, share, remove) to fit; never raise the budget for a feature.
- **Independent means independent.** When he asks for a review, do not build it on earlier audits.

## 3. Product judgement he applies

- **Permissive defaults, user in control.** He reversed a forced 90-day key expiry to "Never" with options. Limits become a choice, the least restrictive is the default. Keep protections that cost users nothing.
- **Configurable, not hard-coded.** Modular, works with parts switched off, no region baked in, self-hosters can manage it ("selfhosters should be able to manage this too ofc and put custom stuff").
- **No pointless knobs.** "why would a self hoster ever need to set both of these?"
- **Every element earns its place.** He cuts anything that repeats another control or adds nothing: "this move icon is redundant when i can already drag the top bar", "Mod details feels redundant", "whats this section, kinda bullshiet?". Before delivering, remove what he would.
- **Extra detail is opt-in.** Drill-downs, comparisons and detail views start off, even when he suggested them on ("should be off by default"). The default screen stays minimal.
- **Direct controls.** Actions sit on the bar where the eye is, plus a right-click menu, not in a corner picker ("instead of this shit, just add to the top bar all the options"). Every window moves, resizes from any edge, closes for good with ×, and never ends up off screen.
- **Announce features in the product**, as one-time tips or hover hints, not in release notes.
- **Manual first.** Integrations are optional; the feature must work without them.
- **Fast and fluid.** Perceived speed beats features. No reloads, no remounts, nothing "clunky".
- **Native feel.** "some toasts and popups are not native to the app": themed dialogs, no OS alerts.
- **Privacy by default.** Do not name providers in public or legal text ("Don't specify names").
- **Lead with the real value.** In pitches and copy, the joined-up value and less mental load come first; AI comes last as the "mind blow". The plain version is "boring".

## 4. Visual and copy

- **Mockups first for visual changes**: build them with the pick-page skill (2 to 4 options, Recommended, saves on click, checked before sending).
- **The project's design language wins** over generic design advice.
- **No slop.** "did you not do the antislop?" Short, factual, written for an engineer, his own phrasing where possible. In UI, labels only: no hint lines or captions under controls. Small uppercase eyebrow labels "read too claudish". No emoji in chrome, no em dashes.
- **Real product, not drawings.** He rejected drawn scenes twice ("ugly").
- **Things he disliked:** edge fades, egg shapes, grey dotted lines, tight rings around marks, two rows that look alike, the same data shown twice, wide screens that are a stretched phone ("pretty rough").

## 5. How you report it

He reads on his phone, often hours later, and answers in one word ("Build", "Merg").

- **Lead with the outcome** in one sentence, with the link. Not the process.
- **Short.** No long-winded replies. Plain words.
- **TL;DR at the bottom** that says what he must decide or do, or "Nothing for you to decide".
- **Name things in words.** Never a ticket or PR number alone ("170, 171 and 181"). Say what each one is, on cards too; the number can follow.
- **Decisions on a card**, one question, options with a recommendation. Keep working on the recommended one while you wait.
- **Blocked on him? Phone-notify him** as well as the card. Not for progress or results.
- **Say what you could not verify** and how he can check it.
- **Test list after a batch**: one line per feature with where to look.
- **No "see above", no "I'll look that up".** Each reply stands on its own.

## Final check

Ask, in his voice: "Is this done, or did you leave me a step? Why does it work? Did you look at it? What did you miss next to it? What here is redundant? Is it slop?" If any answer is weak, fix it before you deliver.

## Appendix: Poetools (woke-poe-trade)

- Game first: nothing stays on screen during play. Situational info lives behind a hover icon; only one-off popups tied to an action (price check, map check) show by themselves.
- Price check: one line per mod on the main screen (extra forms fold under the pseudo row), and no extra trade searches unless he clicks for one.
- Ship flow: adversarial bug review, local checks, self-merge with a standalone `gh pr merge N --squash` once checks pass, then put it on the dev build with woke-dev.cmd right away and move the Event Horizon ticket to Done. Report only when it's live or blocked.
- RAM matters: packaged idle about 233 MB against a 240 MB target, allJs fixed at 5120 KB, startupJs strict. Measure packaged, not dev.
- Speak PoE: game words, game art and the game-look panels; check tooltips against the real game. Check 1080p and 4K, not only 1440p.
- Item data changes need the data-version bump, because master data ships to players at once.