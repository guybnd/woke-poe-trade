// PoE 2 Map mods' Planner tab (map-mods/poe2/planner.ts): waystone mods by
// reward, k-of-n stash search and the trade2 query.
import fs from 'fs'
import path from 'path'
import { describe, expect, it } from 'vitest'
import {
  DEFAULT_POE2_PLANNER, POE2_DEFAULT_TICKS, POE2_PLAN_GOALS, hasTotal, isTicked, statLookups, plannerState, poe2PlanProblem, poe2PlanRows, poe2PlanStashSearch, poe2PlanTradeQuery, poe2RatedAvoid, poe2Ticks
} from '@/web/woke/map-mods/poe2/planner'
import type { Poe2PlannerState } from '@/web/woke/map-mods/poe2/planner'
import { REWARD_WORD, matchMods, modLines } from '@/web/woke/map-mods/poe2/waystone-rules'
import type { WaystoneData } from '@/web/woke/map-mods/poe2/waystone-rules'

const data = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/waystone-mods.json'), 'utf8')) as WaystoneData
const mods = data.waystone
const universe = mods.map(f => f.lines.join('\n'))
const state = (patch: Partial<Poe2PlannerState> = {}) => ({ ...DEFAULT_POE2_PLANNER, ...patch })
const statOf = (mod: { lines: string[], source: string }) => `${mod.source === 'desecrated' ? 'desecrated' : 'explicit'}.${mod.lines[0].length}`

describe('PoE 2 waystone planner', () => {
  it('lists the mods that add the goal, best first, half the best or more', () => {
    const rows = poe2PlanRows(mods, 'rarity')
    expect(rows.length).toBeGreaterThan(2)
    const best = rows[0].value
    expect(rows.every(r => r.value * 2 >= best && r.mod.rewards.rarity === r.value)).toBe(true)
    expect(rows.map(r => r.value)).toEqual([...rows.map(r => r.value)].sort((a, b) => b - a))
  })

  it('starts mods rated Bad unticked, and still avoids Bad mods it does not list', () => {
    const rows = poe2PlanRows(mods, 'pack')
    const bad = rows[0].key
    const ratings = { [bad]: 'deadly' as const }
    expect(isTicked(rows[0], state(), ratings)).toBe(false)
    expect(isTicked(rows[0], state({ on: [bad] }), ratings)).toBe(true)
    const other = mods.find(m => !m.rewards.pack)!
    expect(poe2RatedAvoid(mods, rows, { [other.lines[0]]: 'deadly' }).map(r => r.key)).toEqual([other.lines[0]])
  })

  it('ticks only the best mods by default, so need 2 and 3 give a usable stash search', () => {
    for (const goal of POE2_PLAN_GOALS) {
      const rows = poe2PlanRows(mods, goal)
      for (const need of [1, 2, 3]) {
        const st = state({ goal, need })
        const t = poe2Ticks(rows, st, {}, universe)
        expect(t.ticked.size).toBeLessThanOrEqual(POE2_DEFAULT_TICKS)
        expect(t.ticked.size).toBeGreaterThanOrEqual(need)
        // The best ones, in list order; the rest left out, neither counted nor avoided.
        expect([...t.ticked]).toEqual(rows.slice(0, t.ticked.size).map(r => r.key))
        expect(t.left.size + t.ticked.size).toBe(rows.length)
        expect(t.searchRows.every(r => t.ticked.has(r.key))).toBe(true)
        const s = poe2PlanStashSearch(t.searchRows, t.ticked, st, universe)
        expect(s.problem, `${goal} need ${need}`).toBeUndefined()
        expect(s.tooLong, `${goal} need ${need}`).toBe(false)
      }
    }
    // Waystone Drop Chance has 20+ mods: all ticked, 2 of them is too much for the stash box.
    const ws = poe2PlanRows(mods, 'waystones')
    expect(ws.length).toBeGreaterThan(POE2_DEFAULT_TICKS)
    const all = poe2PlanStashSearch(ws, new Set(ws.map(r => r.key)), state({ goal: 'waystones', need: 2 }), universe)
    expect(all.tooLong).toBe(true)
  })

  it('keeps hand ticks and avoids hand unticks and Bad mods on top of the default ticks', () => {
    const rows = poe2PlanRows(mods, 'waystones')
    const last = rows[rows.length - 1].key
    const t = poe2Ticks(rows, state({ goal: 'waystones', need: 2, on: [last], off: [rows[0].key] }), { [rows[1].key]: 'deadly' }, universe)
    expect(t.ticked.has(last)).toBe(true)
    expect(t.ticked.has(rows[0].key) || t.ticked.has(rows[1].key)).toBe(false)
    expect(t.searchRows.map(r => r.key)).toEqual(expect.arrayContaining([rows[0].key, rows[1].key]))
  })

  it('finds real waystones with the default ticks', () => {
    const fixtures = path.join(__dirname, '../../../../testing/fixtures/poe2')
    // The stash box's terms all hold (a "!" term must not).
    const stashMatch = (search: string, text: string) => [...search.matchAll(/"([^"]*)"|(\S+)/g)].map(m => m[1] ?? m[2]).every(t => {
      const not = t.startsWith('!')
      return new RegExp(not ? t.slice(1) : t, 'im').test(text) !== not
    })
    // The item as the game shows it: no {mod} headers or roll ranges.
    const shown = (raw: string) => raw.replace(/\r/g, '').split('\n').filter(l => !l.startsWith('{'))
      .map(l => l.replace(/(\d)\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)/g, '$1').replace(/\s+—\s+Unscalable Value$/, '')).join('\n')
    const rolled = (m: { tiers?: number[][][] }) => (l: string) => { let i = 0; return l.replace(/#/g, () => String(m.tiers?.[0]?.[i++]?.[0] ?? 10)) }
    let checked = 0
    for (const f of ['RareWaystoneT15Corrupted', 'RareMap', 'WaystoneMagic']) {
      const raw = fs.readFileSync(path.join(fixtures, `${f}.txt`), 'utf8')
      const has = new Set(matchMods(modLines(raw), mods).map(m => m.mod?.lines[0]))
      for (const goal of POE2_PLAN_GOALS) {
        const rows = poe2PlanRows(mods, goal)
        for (const need of [2, 3]) {
          const st = state({ goal, need })
          const t = poe2Ticks(rows, st, {}, universe)
          const s = poe2PlanStashSearch(t.searchRows, t.ticked, st, universe)
          const own = [...t.ticked].filter(k => has.has(k)).length
          const want = own >= need
          expect(stashMatch(s.text, shown(raw)), `${f} ${goal} need ${need}`).toBe(want)
          // The same waystone with `need` of the ticked mods rolled on it is found; one fewer is not.
          const ticked = rows.filter(r => t.ticked.has(r.key) && !has.has(r.key))
          const withMods = (n: number) => [shown(raw), ...ticked.slice(ticked.length - n).flatMap(r => r.mod.lines.map(rolled(r.mod)))].join('\n')
          expect(stashMatch(s.text, withMods(need)), `${f} ${goal} + ${need}`).toBe(true)
          expect(stashMatch(s.text, withMods(need - 1)), `${f} ${goal} + ${need - 1}`).toBe(own + need - 1 >= need)
          checked++
        }
      }
    }
    expect(checked).toBe(24)
  })

  it('names Monster Rarity as the 0.5 tooltip does and gives it a total', () => {
    expect(REWARD_WORD.magicRare).toBe('Monster Rarity')
    expect(hasTotal('magicRare')).toBe(true)
    const rows = poe2PlanRows(mods, 'magicRare').slice(0, 2)
    const ticked = new Set(rows.map(r => r.key))
    const term = (total: number) => {
      const s = poe2PlanStashSearch(rows, ticked, state({ goal: 'magicRare', need: 1, total }), universe)
      expect(s.tooLong).toBe(false)
      return new RegExp(s.text.match(/"(\(ster rarity[^"]*)"/)![1], 'i')
    }
    // RareWaystoneT15Corrupted: "Monster Rarity: +23% (augmented)", "Item Rarity: +56%".
    const raw = fs.readFileSync(path.join(__dirname, '../../../../testing/fixtures/poe2/RareWaystoneT15Corrupted.txt'), 'utf8')
    expect(term(20).test(raw)).toBe(true)
    expect(term(30).test(raw)).toBe(false)
    expect(term(30).test('Item Rarity: +56%')).toBe(false)
    // An older copy with the two lines: the rare one counts.
    expect(term(20).test('Magic Monsters: +40%\nRare Monsters: +25%')).toBe(true)
    expect(term(30).test('Magic Monsters: +40%\nRare Monsters: +25%')).toBe(false)
    const q = poe2PlanTradeQuery(rows, ticked, state({ goal: 'magicRare', need: 1, total: 20, tier: 0 }), statOf)!
    expect(q.filters.map_filters?.filters).toEqual({ map_rare_monsters: { min: 20 } })
  })

  it('says why the counts cannot be met', () => {
    const rows = poe2PlanRows(mods, 'rarity')
    expect(poe2PlanProblem(rows, new Set([rows[0].key]), state({ need: 2 }))).toBe('Tick at least 2 mods.')
    const pre = rows.filter(r => r.prefix).length
    expect(poe2PlanProblem(rows, new Set(rows.map(r => r.key)), state({ need: 1, pre: pre + 1 }))).toMatch(/prefixes/)
  })

  it('builds a stash search with one term per group, the avoided mods and the total', () => {
    const rows = poe2PlanRows(mods, 'rarity').slice(0, 3)
    const ticked = new Set(rows.map(r => r.key))
    const s = poe2PlanStashSearch(rows, ticked, state({ need: 2, total: 80 }), universe)
    expect(s.problem).toBeUndefined()
    // 2 of 3: every pair of the three holds one.
    const terms = s.text.match(/"[^"]*"/g) ?? []
    expect(terms.filter(t => !t.startsWith('"em rarity')).length).toBe(3)
    expect(s.text).toContain('"em rarity: \\+')
    expect(Object.keys(s.tokens).sort()).toEqual(rows.map(r => r.key).sort())
    // Each token matches its own mod's text and no other mod's.
    for (const r of rows) {
      const t = s.tokens[r.key].replace(/^"|"$/g, '')
      expect(new RegExp(t, 'i').test(r.mod.lines.join('\n'))).toBe(true)
    }
  })

  it('makes a trade2 waystone search that counts the ticked mods', () => {
    const rows = poe2PlanRows(mods, 'waystones')
    const ticked = new Set(rows.slice(0, 4).map(r => r.key))
    const q = poe2PlanTradeQuery(rows, ticked, state({ goal: 'waystones', need: 2, total: 100, tier: 15 }), statOf)!
    expect(q.filters.type_filters.filters.category.option).toBe('map.waystone')
    expect(q.filters.map_filters?.filters).toEqual({ map_tier: { min: 15 }, map_bonus: { min: 100 } })
    const count = q.stats.find(s => s.type === 'count')!
    expect(count.value?.min).toBe(2)
    expect(q.stats.find(s => s.type === 'not')?.filters.length).toBeGreaterThan(0)
    expect(poe2PlanTradeQuery(rows, new Set(), state({ need: 2 }), statOf)).toBeNull()
  })

  it('gives a mod sharing a line with another a token of its own, and 1000%+ drop chance totals', () => {
    const abyssal = mods.find(m => m.lines.length > 1 && m.lines.includes('Area contains # additional Abysses'))!
    const single = mods.find(m => m.lines.length === 1 && m.lines[0] === 'Area contains # additional Abysses')!
    const row = (m: typeof abyssal) => ({ mod: m, key: m.lines[0], value: 1, prefix: m.kind === 'P', desecrated: false })
    const rows = [row(abyssal), row(single)]
    const s = poe2PlanStashSearch(rows, new Set(rows.map(r => r.key)), state({ need: 1 }), universe)
    expect(s.tokens[abyssal.lines[0]]).not.toBe(s.tokens[single.lines[0]])
    const ws = poe2PlanRows(mods, 'waystones').slice(0, 2)
    const w = poe2PlanStashSearch(ws, new Set(ws.map(r => r.key)), state({ goal: 'waystones', need: 1, total: 300 }), universe)
    expect(w.text).toContain('[1-9][0-9][0-9][0-9]')
  })

  it('looks a stat up by all its lines, then with numbers filled in', () => {
    const marked = mods.find(m => m.lines[0].startsWith('Players are Marked for Death'))!
    expect(statLookups(marked)[0]).toBe(marked.lines.join('\n'))
    const noDamage = mods.find(m => m.lines[0].startsWith('Players and their Minions deal no damage'))!
    expect(statLookups(noDamage)).toContain('Players and their Minions deal no damage for 3 out of every 10 seconds')
  })

  it('falls back to rarity for a goal it does not know', () => {
    expect(plannerState({ goal: 'effect' as never }).goal).toBe('rarity')
    expect(plannerState(undefined)).toEqual(DEFAULT_POE2_PLANNER)
  })
})
