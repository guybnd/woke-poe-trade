// PoE 2 Map mods' Planner tab (map-mods/poe2/planner.ts): waystone mods by
// reward, k-of-n stash search and the trade2 query.
import fs from 'fs'
import path from 'path'
import { describe, expect, it } from 'vitest'
import {
  DEFAULT_POE2_PLANNER, isTicked, plannerState, poe2PlanProblem, poe2PlanRows, poe2PlanStashSearch, poe2PlanTradeQuery, poe2RatedAvoid
} from '@/web/woke/map-mods/poe2/planner'
import type { Poe2PlannerState } from '@/web/woke/map-mods/poe2/planner'
import type { WaystoneData } from '@/web/woke/map-mods/poe2/waystone-rules'

const data = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/waystone-mods.json'), 'utf8')) as WaystoneData
const mods = data.waystone
const universe = mods.map(f => f.lines.join('\n'))
const state = (patch: Partial<Poe2PlannerState> = {}) => ({ ...DEFAULT_POE2_PLANNER, ...patch })
const statOf = (line: string, desecrated: boolean) => `${desecrated ? 'desecrated' : 'explicit'}.${line.length}`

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

  it('falls back to rarity for a goal it does not know', () => {
    expect(plannerState({ goal: 'effect' as never }).goal).toBe('rarity')
    expect(plannerState(undefined)).toEqual(DEFAULT_POE2_PLANNER)
  })
})
