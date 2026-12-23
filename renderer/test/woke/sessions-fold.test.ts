// Session story and Death recap became part of Sessions: what an updated
// config keeps, and that nothing of the old two stays behind.
import { describe, expect, it } from 'vitest'
import { foldIntoSessions, initAnalyticsWidget } from '@/web/woke/analytics/widget'
import { parsePins } from '@/web/woke/pins/pins'

const STORY = { wmId: 5, wmType: 'woke-session-story', chipKey: 'Alt + J', chipPlace: 'center' }
const DEATHS = { wmId: 6, wmType: 'woke-death-recap' }
const SESSIONS = { wmId: 7, wmType: 'woke-session-analytics', wmTitle: 'Sessions', wmWants: 'show', anchor: { pos: 'tl', x: 3, y: 4 }, range: '7d', wokeSizes: { panel: { w: 900 } } }
type Any = any
const config = (widgets: object[], off: string[] = [], dock?: object): Any =>
  structuredClone({ widgets: [{ wmId: 1, wmType: 'settings' }, ...widgets], woke: { setupDone: true, off, ...(dock ? { dock } : {}) } })
const sessions = (c: Any) => c.widgets.filter((w: Any) => w.wmType === 'woke-session-analytics')
const fold = (c: Any) => { foldIntoSessions(c); return c }

describe('foldIntoSessions', () => {
  it("keeps the window as it was, and drops the other two with the pop-up's key", () => {
    const c = fold(config([STORY, DEATHS, SESSIONS]))
    expect(sessions(c)).toEqual([SESSIONS])
    expect(c.widgets.map((w: Any) => w.wmType)).toEqual(['settings', 'woke-session-analytics'])
    expect(JSON.stringify(c)).not.toContain('Alt + J')
    expect(c.woke.off).toEqual([])
  })

  it.each([
    ['Session story', [STORY, DEATHS, SESSIONS], ['session-analytics', 'death-recap']],
    ['Death recap', [STORY, DEATHS, SESSIONS], ['session-analytics', 'session-story']],
    ['Session analytics', [STORY, DEATHS, SESSIONS], ['session-story', 'death-recap']]
  ])('only %s on: Sessions is on', (_name, widgets, off) => {
    const c = fold(config(widgets, [...off, 'market']))
    expect(c.woke.off).toEqual(['market'])
    expect(sessions(c)).toHaveLength(1)
  })

  it('all three off: Sessions is off', () => {
    const c = fold(config([STORY, DEATHS, SESSIONS], ['market', 'session-story', 'death-recap', 'session-analytics']))
    expect(c.woke.off).toEqual(['market', 'session-analytics'])
  })

  it('Session analytics never placed: a hidden Sessions window, on, with an id of its own', () => {
    const c = fold(config([STORY, DEATHS]))
    expect(sessions(c)).toEqual([initAnalyticsWidget(7)])
    expect(sessions(c)[0].wmWants).toBe('hide')
    expect(c.woke.off).toEqual([])
  })

  it('the other two off and Session analytics never placed: Sessions is off', () => {
    const c = fold(config([STORY, DEATHS], ['session-story', 'death-recap']))
    expect(sessions(c)).toHaveLength(1)
    expect(c.woke.off).toEqual(['session-analytics'])
  })

  it("the toolbar: Session story's pin becomes Sessions', Death recap's goes, and no name is left for the next window", () => {
    const rail = { wmId: 2, wmType: 'menu', pinned: [6, 5, 1], labels: { 5: 'My story', 6: 'Deaths', 1: 'Set' } }
    const menu = (c: Any) => c.widgets.find((w: Any) => w.wmType === 'menu')
    expect(menu(fold(config([rail, STORY, DEATHS, SESSIONS])))).toMatchObject({ pinned: [7, 1], labels: { 1: 'Set' } })
    expect(menu(fold(config([{ ...rail, pinned: [5, 7] }, STORY, DEATHS, SESSIONS]))).pinned).toEqual([7])
    const added = fold(config([rail, STORY, DEATHS]))
    expect(menu(added).pinned).toEqual([sessions(added)[0].wmId, 1])
  })

  it('carries over the areas not counted and "Show vaults"', () => {
    const c = fold(config([{ ...STORY, skipAreas: ['Vault'], historySkipped: true }, SESSIONS]))
    expect(sessions(c)[0]).toMatchObject({ skipAreas: ['Vault'], historySkipped: true })
  })

  it('a hidden dock icon stays hidden, and nothing of the old two is left in the dock', () => {
    const c = fold(config([STORY, DEATHS, SESSIONS], [], { hidden: ['session-story', 'death-recap', 'campaign'], noPeek: ['session-story', 'death-recap', 'trade'], dismissed: { 'session-story': 9, 'death-recap': 8, trade: 7 } }))
    expect(c.woke.dock).toEqual({ hidden: ['session-analytics', 'campaign'], noPeek: ['trade'], dismissed: { 'session-analytics': 9, trade: 7 } })
  })

  it('runs again without changing anything, and leaves Sessions switched off afterwards off', () => {
    const c = fold(config([STORY, DEATHS, SESSIONS]))
    c.woke.off.push('session-analytics')
    const before = structuredClone(c)
    expect(fold(c)).toEqual(before)
  })

  it('a config from before the app had modules', () => {
    const c: Any = { widgets: [structuredClone(STORY)] }
    fold(c)
    expect(sessions(c)).toHaveLength(1)
    expect(c.woke).toBeUndefined()
  })
})

it("the window's old name becomes Sessions, a name of your own stays", () => {
  const title = (wmTitle: string) => fold({ widgets: [{ wmType: 'woke-session-analytics', wmTitle }] }).widgets[0].wmTitle
  expect(['Session analytics', 'Farm log'].map(title)).toEqual(['Sessions', 'Farm log'])
})

describe('pinned dock icons', () => {
  const pin = (id: string) => ({ id: `dock:${id}`, kind: 'dock', title: id, icon: 'x', opacity: 1, spots: { town: { x: 1, y: 2 } }, data: { id } })
  it("a pinned Session story icon is Sessions' now, once; Death recap's is gone", () => {
    const got = parsePins(JSON.stringify([pin('session-story'), pin('death-recap'), pin('session-analytics'), pin('campaign')]))
    expect(got.map(p => [p.id, p.data])).toEqual([['dock:session-analytics', { id: 'session-analytics' }], ['dock:campaign', { id: 'campaign' }]])
    expect(got[0].title).toBe('Sessions')
    expect(got[0].spots).toEqual({ town: { x: 1, y: 2 } })
  })
})
