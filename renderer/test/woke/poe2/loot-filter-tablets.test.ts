// Precursor tablets (PoE 2) show at every strictness, priced or not. poe.ninja
// prices no plain tablet, and since PR 1557 the day-one table guesses none, so
// nothing about a tablet's price may hide it (Guy, 15 Dec: are tablets always
// shown?). NeverSink 2 1.0's own files, real tablets.
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { reactive } from 'vue'
import { useLoot2 } from '@/web/woke/loot-filter/poe2/store'
import { defaultPoe2Loot, normalizePoe2Loot } from '@/web/woke/loot-filter/poe2/edits'
import type { Poe2LootState } from '@/web/woke/loot-filter/poe2/edits'
import { itemFacts2 } from '@/web/woke/loot-filter/poe2/match'
import { readLists2 } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import type { Poe2DataItem } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import type { Prices2 } from '@/web/woke/loot-filter/poe2/safety2'

const ROOT = path.join(__dirname, '../../../../testing/fixtures')
const FIX = path.join(ROOT, 'filters/neversink2-1.0')
const LEVELS = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']
const TEXTS = LEVELS.map(l => zlib.gunzipSync(fs.readFileSync(path.join(FIX, `${l}.filter.gz`))).toString('utf8'))
const items = fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/en/items.ndjson'), 'utf8').trim().split('\n').map(l => JSON.parse(l) as Poe2DataItem)
const lists = readLists2(items)

vi.mock('@/web/woke/shared/host', () => ({
  hostRequest: async (name: string, args: { level?: number }) => {
    switch (name) {
      case 'ns2-download': return { version: 'v1' }
      case 'ns2-latest': return { version: 'v1' }
      case 'ns2-read': return { text: TEXTS[args.level ?? 1] }
      case 'filter-write': return { path: 'x', created: false }
      default: return null
    }
  }
}))
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: {} }))
vi.mock('@/web/woke/shared/game-log', () => ({ onGameLog: () => () => {} }))
vi.mock('@/web/woke/ui/layer', () => ({ toast () {} }))

beforeEach(() => { vi.spyOn(console, 'warn').mockImplementation(() => {}) })

const plain = (base: string) => ['Item Class: Tablet', 'Rarity: Normal', base, '--------', 'Item Level: 80'].join('\n')
const TABLETS: Record<string, string> = {
  'Abyss Tablet (normal)': plain('Abyss Tablet'),
  'Breach Tablet (normal)': plain('Breach Tablet'),
  'Delirium Tablet (normal)': plain('Delirium Tablet'),
  'Ritual Tablet (normal)': plain('Ritual Tablet'),
  'Expedition Tablet (magic)': fs.readFileSync(path.join(ROOT, 'poe2/TabletMagic.txt'), 'utf8'),
  'Expedition Tablet (rare)': fs.readFileSync(path.join(ROOT, 'poe2/TabletRareRemnant.txt'), 'utf8'),
  'Expedition Tablet (rare, corrupted)': fs.readFileSync(path.join(ROOT, 'poe2/TabletCorruptedFiveMods.txt'), 'utf8')
}

// The safety net only adds shows for priced items, so it can't change this.
async function store (safety: boolean) {
  const s = reactive(normalizePoe2Loot({ ...defaultPoe2Loot(), safety: { on: safety, minDiv: 0.1 } })) as Poe2LootState
  s.ns.level = 1
  // No price for any tablet: poe.ninja has none, and nor does the day-one table.
  const prices: Prices2 = { divine: 100, item: () => null, unique: () => null }
  const st = useLoot2(() => s, undefined, undefined, undefined, undefined, undefined, () => ({ lists, prices }))
  await st.load()
  return st
}

describe('Precursor tablets show at every strictness (PoE 2)', () => {
  {
    it('unpriced, normal to rare', async () => {
      const st = await store(false)
      const hidden: string[] = []
      for (const [label, text] of Object.entries(TABLETS)) {
        const facts = { ...itemFacts2(text, null), areaLevel: 82 }
        for (let level = 0; level < LEVELS.length; level++) {
          const m = await st.levelMatch(level, facts)
          // By the tablets' own step (Fragments and tablets), not a catch-all.
          const type = m?.final?.block.type ?? ''
          if (m?.visibility !== 'Show' || !/^fragments/.test(type)) hidden.push(`${label} @ ${LEVELS[level]}: ${m?.visibility ?? 'no match'} ${type}`)
        }
      }
      expect(hidden).toEqual([])
    })
  }
})
