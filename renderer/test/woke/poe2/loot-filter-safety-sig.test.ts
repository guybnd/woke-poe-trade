// PoE 2's safety net in the editor's store (Guy's pick `safety`): what the
// net lists counts toward "unsaved" as in PoE 1 (new prices that change the
// list leave the file unsaved), and its switch and line are kept.
import fs from 'fs'
import path from 'path'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { reactive } from 'vue'
import { useLoot2 } from '@/web/woke/loot-filter/poe2/store'
import { defaultPoe2Loot, normalizePoe2Loot } from '@/web/woke/loot-filter/poe2/edits'
import type { Poe2LootState } from '@/web/woke/loot-filter/poe2/edits'
import { readLists2 } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import type { Poe2DataItem } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import type { Prices2 } from '@/web/woke/loot-filter/poe2/safety2'

const items = fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/en/items.ndjson'), 'utf8').trim().split('\n').map(l => JSON.parse(l) as Poe2DataItem)
const lists = readLists2(items)
const OMEN = lists.omens[0]

// NeverSink's step that hides the omen, as its file has it.
const FILTER = [
  'Show # $type->currency $tier->t1',
  '\tBaseType == "Divine Orb"',
  '\tSetFontSize 45',
  '',
  'Hide # $type->currency->omen $tier->hide',
  `\tBaseType == "${OMEN}"`,
  ''
].join('\n')

const sent = vi.hoisted(() => ({ writes: [] as unknown[] }))

vi.mock('@/web/woke/shared/host', () => ({
  hostRequest: async (name: string, args: unknown) => {
    switch (name) {
      case 'ns2-download': return { version: 'v1' }
      case 'ns2-latest': return { version: 'v1' }
      case 'ns2-read': return { text: FILTER }
      case 'filter-write': sent.writes.push(args); return { path: 'x', created: false }
      default: return null
    }
  }
}))
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: {} }))
vi.mock('@/web/woke/shared/game-log', () => ({ onGameLog: () => () => {} }))
vi.mock('@/web/woke/ui/layer', () => ({ toast () {} }))
vi.mock('@/web/woke/loot-filter/sounds', async (orig) => ({
  ...(await orig<typeof import('@/web/woke/loot-filter/sounds')>()),
  installPackSounds: async () => 0
}))

beforeEach(() => {
  sent.writes = []
  vi.spyOn(console, 'warn').mockImplementation(() => {})
})

beforeEach(() => {
  sent.writes = []
  vi.spyOn(console, 'warn').mockImplementation(() => {})
})

const DIV = 100
async function storeWith (state: Poe2LootState, omenChaos: { v: number | null }) {
  const s = reactive(state) as Poe2LootState
  const prices: Prices2 = { divine: DIV, item: n => n === OMEN ? omenChaos.v : null, unique: () => null }
  const store = useLoot2(() => s, undefined, undefined, undefined, undefined, undefined, () => ({ lists, prices }))
  await store.load()
  return { s, store }
}

describe('PoE 2 safety net in the editor', () => {
  it('lists a hidden omen worth the line, and a list that changes leaves the file unsaved', async () => {
    const price = reactive({ v: 2 * DIV as number | null })
    const { s, store } = await storeWith(normalizePoe2Loot(defaultPoe2Loot()), price)
    expect(store.netCount.value).toBe(1)
    expect(await store.save()).not.toBeNull()
    expect(store.dirty.value).toBe(false)
    expect((sent.writes[0] as { text: string }).text).toContain('woke->safety')
    expect(s.savedNetSig).toContain(OMEN)
    // poe.ninja drops it under the line: the file still shows it, so unsaved.
    price.v = 0.001 * DIV
    expect(store.netCount.value).toBe(0)
    expect(store.dirty.value).toBe(true)
  })

  it('the switch and line are kept, and off lists nothing', async () => {
    const price = reactive({ v: 2 * DIV as number | null })
    const { s, store } = await storeWith(normalizePoe2Loot(defaultPoe2Loot()), price)
    store.setSafety({ on: false })
    expect(s.safety).toEqual({ on: false, minDiv: 0.1 })
    expect(store.netCount.value).toBe(0)
    store.setSafety({ on: true, minDiv: 500 })
    expect(s.safety).toEqual({ on: true, minDiv: 500 })
    expect(store.netCount.value).toBe(0)
    store.setSafety({ minDiv: -3 })
    expect(s.safety.minDiv).toBe(0.1)
  })

  it('a file saved before the net existed reads as saved while the net lists nothing', async () => {
    const price = reactive({ v: null as number | null })
    const { store } = await storeWith(normalizePoe2Loot(defaultPoe2Loot()), price)
    await store.save()
    expect(store.dirty.value).toBe(false)
  })
})
