// Loot filter round trip: parse a real filter, write it back, parse that
// again, and nothing may change. Three properties, on NeverSink's real PoE 1
// and PoE 2 filters (every strictness) plus the hand-made fixtures:
//
//  1. Untouched: writing back a parsed filter gives the same bytes (BOM, CRLF
//     and all), so a save never rewrites lines the editor didn't touch.
//  2. Rewritten: with every block marked edited, each block is written from
//     its parsed parts. Reading that text again gives the same blocks, and
//     writing it once more gives the same text (a fixed point).
//  3. Same drops: real item copies from each game land on the same rule, with
//     the same look and sound, in the original and in the rewritten filter.
//
// Plus a seeded random check of single rule lines (conditions and actions
// built from the words the real filters use), so a value the fixtures don't
// have yet can't slip a bad line past formatCondition.
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { beforeAll, describe, expect, it } from 'vitest'
import { formatAction, formatCondition, parseCondition, parseFilter, parseRuleLine, serializeFilter, tokenize } from '@/web/woke/loot-filter/parse'
import type { FilterBlock, FilterDoc } from '@/web/woke/loot-filter/parse'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { matchItem } from '@/web/woke/loot-filter/match'
import type { MatchResult } from '@/web/woke/loot-filter/match'
import { parseClipboard } from '@/parser'
import { FIXTURES, fixture, fixtureFiles, loadGameData } from '../helpers/game-data'

const gz = (rel: string) => zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, rel))).toString('utf8')
const levels = (dir: string) => fs.readdirSync(path.join(FIXTURES, dir)).filter(f => f.endsWith('.filter.gz')).sort()

const POE1 = [
  ...levels('filters/neversink').map(f => ({ name: `neversink/${f}`, text: gz(`filters/neversink/${f}`) })),
  ...levels('filters/neversink-latest').map(f => ({ name: `neversink-latest/${f}`, text: gz(`filters/neversink-latest/${f}`) })),
  { name: 'neversink-presets', text: fs.readFileSync(path.join(FIXTURES, 'filters/neversink-presets.filter'), 'utf8') },
  { name: 'neversink-sample', text: fs.readFileSync(path.join(FIXTURES, 'filters/neversink-sample.filter'), 'utf8') }
]
const POE2 = [
  ...levels('filters/neversink2').map(f => ({ name: `neversink2/${f}`, text: gz(`filters/neversink2/${f}`) })),
  // NeverSink 2 1.0.0, the file the app downloads from PoE 2's 1.0 launch.
  ...levels('filters/neversink2-1.0').map(f => ({ name: `neversink2-1.0/${f}`, text: gz(`filters/neversink2-1.0/${f}`) })),
  { name: 'neversink2-regular-trimmed', text: fs.readFileSync(path.join(FIXTURES, 'filters/neversink2-regular-trimmed.filter'), 'utf8') }
]

// Every block written from its parsed parts, as an edit would.
function rewrite (doc: FilterDoc): FilterDoc {
  for (const b of doc.blocks) b.dirty = true
  return doc
}

// What the game reads from a block, without positions and raw text.
const shape = (b: FilterBlock) => ({
  visibility: b.visibility,
  disabled: b.disabled,
  comment: b.comment,
  type: b.type,
  tier: b.tier,
  continue: b.continue,
  conditions: b.conditions.map(c => [c.key, c.op, c.count, c.values]),
  actions: b.actions.map(a => [a.key, a.args])
})

function checkFilter (text: string): void {
  const doc = parseFilter(text)
  expect(doc.blocks.length).toBeGreaterThan(0)
  // 1. Untouched blocks keep their bytes.
  expect(serializeFilter(doc) === text).toBe(true)
  // 2. Rewritten blocks read back the same, and the text is a fixed point.
  const once = serializeFilter(rewrite(parseFilter(text)))
  const again = parseFilter(once)
  expect(again.blocks.length).toBe(doc.blocks.length)
  const bad = doc.blocks.findIndex((b, i) => JSON.stringify(shape(b)) !== JSON.stringify(shape(again.blocks[i])))
  if (bad >= 0) expect(shape(again.blocks[bad]), `block at line ${doc.blocks[bad].line}`).toEqual(shape(doc.blocks[bad]))
  expect(serializeFilter(rewrite(again)) === once).toBe(true)
  expect([again.eol, again.bom, again.ruthless, again.version, again.strictness]).toEqual([doc.eol, doc.bom, doc.ruthless, doc.version, doc.strictness])
}

// Same rule (by position), same visibility, same look and sound.
const outcome = (m: MatchResult) => ({
  block: m.final?.block.index ?? null,
  visibility: m.visibility,
  actions: m.actions.map(a => [a.key, a.args])
})

describe('loot filter round trip, PoE 1', () => {
  for (const f of POE1) it(f.name, () => checkFilter(f.text))

  it('keeps a byte order mark and Windows line ends', () => {
    const text = '﻿' + POE1[0].text.replace(/\r?\n/g, '\r\n')
    checkFilter(text)
    expect([parseFilter(text).eol, parseFilter(text).bom]).toEqual(['\r\n', true])
  })

  it('real item copies land on the same rule after a rewrite', async () => {
    await loadGameData()
    const files = fixtureFiles('items', '.txt')
    expect(files.length).toBeGreaterThan(30)
    for (const level of ['1-REGULAR', '3-STRICT']) {
      const text = gz(`filters/neversink/${level}.filter.gz`)
      const before = parseFilter(text)
      const after = parseFilter(serializeFilter(rewrite(parseFilter(text))))
      let ruled = 0
      for (const file of files) {
        const copy = fixture(`items/${file}`)
        const res = parseClipboard(copy)
        const facts = { ...itemFacts(copy, res.isOk() ? res.value : null), areaLevel: 83 }
        const a = matchItem(before, facts)
        if (a.final) ruled++
        expect(outcome(matchItem(after, facts)), `${level} ${file}`).toEqual(outcome(a))
      }
      // The check means something only if real items reach real rules.
      expect(ruled).toBeGreaterThan(files.length / 2)
    }
  })
})

describe('loot filter round trip, PoE 2', () => {
  for (const f of POE2) it(f.name, () => checkFilter(f.text))

  it('real PoE 2 item copies land on the same rule after a rewrite', async () => {
    // PoE 2 code loads on demand, as in the app.
    const { itemFacts2, matchItem2 } = await import('@/web/woke/loot-filter/poe2/match')
    const files = fixtureFiles('poe2', '.txt')
    expect(files.length).toBeGreaterThan(30)
    for (const level of ['neversink2/1-REGULAR', 'neversink2/3-STRICT', 'neversink2-1.0/1-REGULAR', 'neversink2-1.0/3-STRICT']) {
      const text = gz(`filters/${level}.filter.gz`)
      const before = parseFilter(text)
      const after = parseFilter(serializeFilter(rewrite(parseFilter(text))))
      let ruled = 0
      for (const file of files) {
        const facts = { ...itemFacts2(fixture(`poe2/${file}`), null), areaLevel: 80 }
        const a = matchItem2(before, facts)
        if (a.final) ruled++
        expect(outcome(matchItem2(after, facts)), `${level} ${file}`).toEqual(outcome(a))
      }
      // The check means something only if real items reach real rules.
      expect(ruled).toBeGreaterThan(files.length / 2)
    }
  })
})

// A small seeded generator (mulberry32), so a failure repeats exactly.
function rng (seed: number): () => number {
  return () => {
    seed |= 0; seed = (seed + 0x6D2B79F5) | 0
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}

describe('single rule lines, seeded random', () => {
  // The words the real filters use, by key: conditions with their values,
  // actions with their arguments.
  const conds = new Map<string, Set<string>>()
  const acts = new Map<string, string[][]>()
  beforeAll(() => {
    for (const f of [POE1[1], POE2[1]]) {
      for (const b of parseFilter(f.text).blocks) {
        for (const c of b.conditions) {
          const set = conds.get(c.key) ?? new Set()
          c.values.forEach(v => set.add(v))
          conds.set(c.key, set)
        }
        for (const a of b.actions) acts.set(a.key, [...(acts.get(a.key) ?? []), a.args])
      }
    }
  })

  it('a condition written and read again is the same condition', () => {
    const r = rng(1337)
    const pick = <T>(xs: T[]) => xs[Math.floor(r() * xs.length)]
    // Names with spaces, apostrophes and a `#` inside the quotes.
    const NAMES = ['Divine Orb', "Maven's Invitation: The Feared", 'Orb of Alchemy', 'Uncut Skill Gem', 'Waystone (Tier 15)', 'Map #2', 'Exalted Orb']
    const OPS = ['', '==', '!=', '<', '<=', '>', '>=', '=']
    const keys = [...conds.keys()]
    expect(keys.length).toBeGreaterThan(20)
    for (let n = 0; n < 3000; n++) {
      const key = pick(keys)
      const pool = [...conds.get(key)!]
      const numeric = pool.every(v => /^-?\d+$/.test(v))
      const named = !numeric && r() < 0.5
      const values = Array.from({ length: 1 + Math.floor(r() * 4) }, () => named ? pick(NAMES) : pick(pool))
      const op = numeric ? pick(OPS) : pick(['', '==', '!=', '>='])
      // A count (`HasExplicitMod >=2 "A" "B"`) only stands before quoted names.
      const count = named && op && r() < 0.2 ? 1 + Math.floor(r() * 4) : null
      const c = { key, op, count, values }
      const line = formatCondition(c)
      const back = parseRuleLine(line)!
      const read = parseCondition(back.key, back.rest)
      expect([read.key, read.op, read.count, read.values], line).toEqual([key, op, count, values])
      expect(formatCondition(read), line).toBe(line)
    }
  })

  it('an action written and read again is the same action', () => {
    expect(acts.size).toBeGreaterThanOrEqual(6)
    for (const [key, all] of acts) {
      for (const args of all.slice(0, 200)) {
        const line = formatAction({ key, args })
        const back = parseRuleLine(line)!
        expect([back.key, tokenize(back.rest)], line).toEqual([key, args])
      }
    }
  })
})
