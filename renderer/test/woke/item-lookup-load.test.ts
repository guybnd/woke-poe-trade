// Item lookup's load states (polish round 2, pick A): the gold bar while a
// page loads, grey bars until it first shows, and the failure card. Same
// webview events in both games (PoE 1's wiki/poedb, PoE 2's poe2wiki/poe2db).
import { describe, expect, it } from 'vitest'
import { IDLE_LOAD, isFailed, isLoading, nextLoad, showPlaceholder } from '@/web/woke/item-lookup/load-state'
import type { LoadEvent, LoadState } from '@/web/woke/item-lookup/load-state'
import { TAB_GLYPHS, TAB_LABELS } from '@/web/woke/item-lookup/lookup'

const run = (events: LoadEvent[], from: LoadState = IDLE_LOAD) => events.reduce(nextLoad, from)
const START: LoadEvent = { type: 'start' }
const STOP: LoadEvent = { type: 'stop' }
const FINISH: LoadEvent = { type: 'finish' }
const fail = (errorCode: number, isMainFrame = true): LoadEvent => ({ type: 'fail', errorCode, isMainFrame })

describe('item lookup load state', () => {
  it('shows nothing before the webview says it started', () => {
    expect(isLoading(IDLE_LOAD)).toBe(false)
    expect(showPlaceholder(IDLE_LOAD)).toBe(false)
    expect(run([STOP])).toEqual(IDLE_LOAD)
  })

  it('a first load shows the bar and the grey bars, then the page', () => {
    const loading = run([START])
    expect(isLoading(loading)).toBe(true)
    expect(showPlaceholder(loading)).toBe(true)
    const done = run([START, FINISH, STOP])
    expect(isLoading(done)).toBe(false)
    expect(showPlaceholder(done)).toBe(false)
    expect(isFailed(done)).toBe(false)
  })

  it('a later load (a link on the site) keeps the page in view under the bar', () => {
    const s = run([START, FINISH, STOP, START])
    expect(isLoading(s)).toBe(true)
    expect(showPlaceholder(s)).toBe(false)
  })

  it('a failed main page shows the card, and stop keeps it', () => {
    const s = run([START, fail(-105), STOP])
    expect(isFailed(s)).toBe(true)
    expect(isLoading(s)).toBe(false)
    expect(showPlaceholder(s)).toBe(false)
    // A late finish (Chromium's error page) doesn't hide the card.
    expect(isFailed(nextLoad(s, FINISH))).toBe(true)
  })

  it('ignores aborted loads (-3) and failures inside the page', () => {
    expect(isFailed(run([START, fail(-3), FINISH, STOP]))).toBe(false)
    expect(isFailed(run([START, fail(-105, false), FINISH, STOP]))).toBe(false)
  })

  it('the grey bars drop once the page text is there (dom-ready), the bar keeps running', () => {
    const s = run([START, { type: 'ready' }])
    expect(showPlaceholder(s)).toBe(false)
    expect(isLoading(s)).toBe(true)
    expect(isFailed(run([fail(-106), { type: 'ready' }], s))).toBe(true)
  })

  it('Try again starts over with the grey bars', () => {
    const s = run([START, FINISH, STOP, START, fail(-106), STOP, START])
    expect(isFailed(s)).toBe(false)
    expect(isLoading(s)).toBe(true)
    expect(showPlaceholder(s)).toBe(true)
    expect(isFailed(run([FINISH, STOP], s))).toBe(false)
  })
})

describe('item lookup tab glyphs', () => {
  it('every tab has a site glyph', () => {
    for (const t of [...Object.keys(TAB_LABELS), 'bookmarks', 'page'] as Array<keyof typeof TAB_GLYPHS>) {
      expect(TAB_GLYPHS[t]).toMatch(/^fas fa-[a-z-]+$/)
    }
  })
})
