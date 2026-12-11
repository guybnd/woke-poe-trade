// Alt+F's By strictness grid (PoE 2) reads each level's file as it would be
// written: with the safety net, as the level in use (store.doc) has it. Bug
// hunt 2026-12-12 LF-2: levelMatch left the net out, so a priced item showed
// ○ hidden at the levels the file would still show it. NeverSink 2 1.0's own
// files, a real Regal Orb.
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
import { SAFETY_RULE_TYPE } from '@/web/woke/loot-filter/safety'

const FIX = path.join(__dirname, '../../../../testing/fixtures/filters/neversink2-1.0')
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

const DIV = 100
const REGAL = { ...itemFacts2(['Item Class: Stackable Currency', 'Rarity: Currency', 'Regal Orb', '--------', 'Stack Size: 1/20'].join('\n'), null), areaLevel: 82 }

async function storeAt (on: boolean) {
  const s = reactive(normalizePoe2Loot({ ...defaultPoe2Loot(), safety: { on, minDiv: 0.1 } })) as Poe2LootState
  s.ns.level = 1
  // poe.ninja: a Regal Orb worth half a divine, well over the 0.1 div line.
  const prices: Prices2 = { divine: DIV, item: n => n === 'Regal Orb' ? 0.5 * DIV : null, unique: () => null }
  const store = useLoot2(() => s, undefined, undefined, undefined, undefined, undefined, () => ({ lists, prices }))
  await store.load()
  return store
}

describe('By strictness with the safety net (PoE 2)', () => {
  it('a Regal Orb NeverSink 2 1.0 hides at Uber plus strict shows there with the net on, as the file writes it', async () => {
    const off = await storeAt(false)
    // NeverSink's own Uber plus strict file hides it.
    expect((await off.levelMatch(6, REGAL))?.visibility).toBe('Hide')
    const on = await storeAt(true)
    const m = await on.levelMatch(6, REGAL)
    expect(m?.visibility).toBe('Show')
    expect(m?.final?.block.type).toBe(SAFETY_RULE_TYPE)
  })
})
