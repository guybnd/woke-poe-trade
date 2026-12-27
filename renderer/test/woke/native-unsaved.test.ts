import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { describe, expect, it } from 'vitest'

// The native app's bridge: its settings must not wipe what the page hasn't told yet.
const src = readFileSync(resolve(__dirname, '../../../spike/native/crates/pages/src/unsaved.js'), 'utf8')
type Kept = { said: (name: string, payload?: unknown) => boolean, came: (contents: string, of?: { had?: number, from?: string }) => void, has: (nth: number) => void }
const make = new Function(`${src}\nreturn unsavedKept`)() as (o: object) => Kept

const tool = (wmId: number, wmWants: string) => ({ wmId, wmType: `t${wmId}`, wmWants })
function page (start: object) {
  const p = { config: JSON.stringify(start), heard: [] as string[], told: [] as string[], theirs: [] as string[] }
  const kept: Kept = make({
    hear: (c: string) => { p.heard.push(c); p.config = c },
    tell: {
      theirs: (c: string) => { p.theirs.push(c) },
      ask: () => {
        kept.said('CLIENT->MAIN::save-config', { contents: p.config, quiet: true })
        kept.said('CLIENT->MAIN::config-flushed', null)
      },
      save: (c: string) => { p.told.push(c) }
    }
  })
  const save = (quiet = true) => kept.said('CLIENT->MAIN::save-config', { contents: p.config, quiet })
  return { p, kept, save, now: () => JSON.parse(p.config) }
}

describe('settings from the native app', () => {
  it('keep a tool the page just opened, and the app hears of it', () => {
    const { p, kept, save, now } = page({ widgets: [tool(1, 'hide')] })
    save()
    p.config = JSON.stringify({ widgets: [tool(1, 'hide'), tool(2, 'show')] })
    kept.came(JSON.stringify({ widgets: [tool(1, 'show')] }))
    expect(now()).toEqual({ widgets: [tool(1, 'show'), tool(2, 'show')] })
    expect(p.told).toEqual([p.config])
  })
  it('win where both changed the same thing', () => {
    const { p, kept, save, now } = page({ size: 1, a: 1, widgets: [] })
    save()
    p.config = JSON.stringify({ size: 2, a: 2, widgets: [] })
    kept.came(JSON.stringify({ size: 3, a: 1, widgets: [] }))
    expect(now()).toEqual({ size: 3, a: 2, widgets: [] })
  })
  it('keep what the page rated in a profile the price check rated too', () => {
    const { p, kept, save, now } = page({ profiles: [{ id: 1, ratings: { a: 'warn' } }, { id: 2, ratings: {} }] })
    save()
    p.config = JSON.stringify({ profiles: [{ id: 2, ratings: {} }, { id: 1, ratings: { a: 'warn', c: 'deadly' } }] })
    kept.came(JSON.stringify({ profiles: [{ id: 1, ratings: { a: 'good' } }, { id: 2, ratings: { b: 'warn' } }] }))
    expect(now()).toEqual({ profiles: [{ id: 2, ratings: { b: 'warn' } }, { id: 1, ratings: { a: 'good', c: 'deadly' } }] })
  })
  it.each(['woke-campaign', 'woke-mechanics'])('never leave %s without its contents and without the mark that has them filled in', (wmType) => {
    const bare = (wmWants: string) => ({ wmId: 2, wmType, wmTitle: '', wmWants, wmFlags: ['uninitialized'] })
    const full = (wmWants: string, wmFlags: string[], own: number) => ({ wmId: 2, wmType, wmTitle: 'T', wmWants, wmFlags, hidden: [own] })
    const all: Array<object | null> = [null]
    for (const w of ['show', 'hide']) {
      all.push(bare(w))
      for (const f of [['invisible-on-blur'], ['invisible-on-blur', 'menu::skip']]) all.push(full(w, f, 1), full(w, f, 2))
    }
    const list = (w: object | null) => JSON.stringify({ widgets: w ? [w] : [] })
    const every = all.flatMap(b => all.flatMap(app => all.map(mine => ({ b, app, mine }))))
    for (const { b, app, mine } of every) {
      const { p, kept, save, now } = page({ widgets: b ? [b] : [] })
      save()
      p.config = list(mine)
      kept.came(list(app))
      for (const w of now().widgets) expect(w.wmFlags.includes('uninitialized') || Array.isArray(w.hidden), JSON.stringify({ b, app, mine, w })).toBe(true)
    }
  })
  it('are taken as they are when the page has nothing of its own', () => {
    const { p, kept, save } = page({ widgets: [tool(1, 'show')] })
    save()
    const shut = JSON.stringify({ widgets: [tool(1, 'hide')] })
    kept.came(shut)
    kept.came(JSON.stringify({ widgets: [] }))
    expect(p.heard).toEqual([shut, '{"widgets":[]}'])
    expect(p.told).toEqual([])
  })
  it('are named as the app sent them, and its own save coming back is not', () => {
    const { p, kept, save } = page({ widgets: [tool(1, 'hide')] })
    save(false)
    kept.came(p.config)
    p.config = JSON.stringify({ widgets: [tool(1, 'hide'), tool(2, 'show')] })
    const sent = JSON.stringify({ widgets: [tool(1, 'show')] })
    kept.came(sent)
    expect(p.theirs).toEqual([sent])
  })
  it('pass its own save back unchanged, with a newer change waiting', () => {
    const { p, kept, save } = page({ a: 1 })
    save(false)
    const own = p.config
    p.config = JSON.stringify({ a: 2 })
    kept.came(own)
    expect(p.heard).toEqual([own])
    expect(p.told).toEqual([])
  })
  it('keep the answer to its question from the app, and nothing else', () => {
    const { kept } = page({ a: 1 })
    expect(kept.said('CLIENT->MAIN::config-flushed', null)).toBe(false)
    expect(kept.said('CLIENT->MAIN::save-config', { contents: '{}', quiet: true })).toBe(false)
  })
})

/* eslint-disable @typescript-eslint/no-explicit-any */
// The page and the app (crates/app/src/held.rs, told here in few words) change the settings
// at once, and what each says is on its way for a while. What you changed last stays.
describe.each(['poe1', 'poe2'])('settings changed on both sides of the native app, %s', (game) => {
  type Any = Record<string, any>
  const start = (): Any => ({ fontSize: 16, league: { poe1: 'a', poe2: 'b' }, widgets: [{ wmId: 1, wmWants: 'hide', tab: 0 }, { wmId: 2, profiles: [{ id: 1, ratings: {} }] }] })
  const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v))
  const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b)
  // Each of these is only changed on one side here.
  const APP: Array<(c: Any, v: any) => any> = [(c, v) => v === undefined ? c.fontSize : (c.fontSize = v), (c, v) => v === undefined ? c.widgets[0].wmWants : (c.widgets[0].wmWants = v)]
  const PAGE: Array<(c: Any, v: any) => any> = [
    (c, v) => v === undefined ? c.league[game] : (c.league[game] = v), (c, v) => v === undefined ? c.widgets[0].tab : (c.widgets[0].tab = v),
    (c, v) => v === undefined ? c.widgets[1].profiles[0].ratings.x : (c.widgets[1].profiles[0].ratings.x = v)
  ]

  function both () {
    const toApp: Any[] = []
    const toPage: Any[] = []
    let seen = 0
    let mine = start()
    const flying: string[] = []
    const kept: Kept = make({
      hear: (c: string) => {
        // As Config.ts: its own save coming back changes nothing.
        const own = flying.indexOf(c)
        if (own !== -1) { flying.splice(0, own + 1); return }
        flying.length = 0
        mine = JSON.parse(c)
        toApp.push({ seen })
      },
      tell: {
        ask: () => { kept.said('CLIENT->MAIN::save-config', { contents: JSON.stringify(mine), quiet: true }) },
        save: (c: string) => { toApp.push({ save: c, quiet: true, seen }) }
      }
    })
    const save = (quiet: boolean) => {
      const contents = JSON.stringify(mine)
      if (!quiet) flying.push(contents)
      if (!kept.said('CLIENT->MAIN::save-config', { contents, quiet })) toApp.push({ save: contents, quiet, seen })
    }

    let ours = start()
    let base = start()
    let out: Array<[number, Any]> = []
    let heard = 0
    let sent = 0
    const merge = (b: any, o: any, t: any): any => {
      if (same(o, b) || same(o, t)) return t
      if (same(t, b)) return o
      if ([b, o, t].every(v => typeof v === 'object' && v !== null)) {
        const m: any = Array.isArray(o) ? [] : {}
        for (const k of new Set([...Object.keys(t), ...Object.keys(o)])) m[k] = merge(b[k], o[k], t[k])
        return m
      }
      return o
    }
    const took = (n: number) => { while (out.length && out[0][0] <= n) base = out.shift()![1] }
    const pass = () => {
      if (same(ours, out.length ? out.at(-1)![1] : base)) return
      const from = heard || sent ? {} : { from: JSON.stringify(base) }
      out.push([++sent, copy(ours)])
      toPage.push({ contents: JSON.stringify(ours), had: heard, nth: sent, ...from })
    }
    const appHears = () => {
      const m = toApp.shift()
      if (!m) return
      took(m.seen)
      if (!m.save) return
      heard++
      const theirs = JSON.parse(m.save)
      ours = copy(merge(base, ours, theirs))
      out = out.map(([n, v]) => [n, copy(merge(base, v, theirs))])
      base = theirs
      if (out.length) { toPage.push({ has: heard }); pass() } else toPage.push(m.quiet ? { has: heard } : { contents: m.save, had: heard })
    }
    const pageHears = () => {
      const m = toPage.shift()
      if (!m) return
      if (m.flush) { save(true); return }
      if (m.has) { kept.has(m.has); return }
      seen = m.nth ?? seen
      kept.came(m.contents, { had: m.had, from: m.from })
    }
    const ask = () => { toPage.push({ flush: true }); pass() }
    const settle = () => { for (let i = 0; i < 3; i++) { ask(); while (toApp.length || toPage.length) { appHears(); pageHears() } } }
    return { save, ask, appHears, pageHears, settle, page: () => mine, app: () => ours }
  }

  it('keep what the page saved while they were on their way', () => {
    const b = both()
    PAGE[0](b.page(), 'mine')
    APP[1](b.app(), 'show')
    b.ask()
    b.pageHears()
    b.pageHears()
    expect([PAGE[0](b.page(), undefined), APP[1](b.page(), undefined)]).toEqual(['mine', 'show'])
    b.settle()
    expect([PAGE[0](b.app(), undefined), APP[1](b.app(), undefined)]).toEqual(['mine', 'show'])
  })
  it('take back a change of the page that the app undid after hearing of it', () => {
    const b = both()
    PAGE[1](b.page(), 5)
    b.save(true)
    b.appHears()
    PAGE[1](b.app(), 0)
    b.ask()
    b.pageHears()
    b.pageHears()
    b.pageHears()
    expect(PAGE[1](b.page(), undefined)).toBe(0)
  })
  it('keep every last change, in whatever order they are heard', () => {
    let seed = 7
    const dice = (n: number) => { seed = (seed * 1103515245 + 12345) & 0x7fffffff; return (seed >> 8) % n }
    for (let run = 0; run < 400; run++) {
      const b = both()
      const last = new Map<(c: Any, v: any) => any, unknown>()
      const did: string[] = []
      for (let i = 1; i <= 24; i++) {
        const what = dice(9)
        did.push(String(what))
        if (what < 2) { APP[what](b.app(), i); last.set(APP[what], i); if (dice(2)) b.ask() } else if (what < 5) { PAGE[what - 2](b.page(), i); last.set(PAGE[what - 2], i); if (dice(3)) b.save(dice(2) === 0) } else if (what < 7) b.appHears()
        else b.pageHears()
        for (const f of PAGE) if (last.has(f) && f(b.page(), undefined) !== last.get(f)) expect.fail(`run ${run}, on the page after ${did}`)
      }
      b.settle()
      for (const [f, v] of last) expect([f(b.app(), undefined), f(b.page(), undefined)], `run ${run}: ${did}`).toEqual([v, v])
    }
  })
})
