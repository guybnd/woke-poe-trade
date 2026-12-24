import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { describe, expect, it } from 'vitest'

// The native app's bridge: its settings must not wipe what the page hasn't told yet.
const src = readFileSync(resolve(__dirname, '../../../spike/native/crates/pages/src/unsaved.js'), 'utf8')
type Kept = { said: (name: string, payload?: unknown) => boolean, came: (contents: string) => void }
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
