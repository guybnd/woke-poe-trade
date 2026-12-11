// PoE 2's loot filter is checked before it is written, as PoE 1's is: the game
// refuses a whole filter over one bad line and keeps the old one, so a save
// that would be refused says why instead of writing the file.
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { afterAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { reactive } from 'vue'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { validateFilter } from '@/web/woke/loot-filter/validate'
import { useLoot2 } from '@/web/woke/loot-filter/poe2/store'
import { applyEdits2, defaultPoe2Loot, normalizePoe2Loot } from '@/web/woke/loot-filter/poe2/edits'
import { filterNames, readFilterNames } from '@/web/woke/loot-filter/poe2/filter-names'
import type { Poe2LootState } from '@/web/woke/loot-filter/poe2/edits'

const FILTER = [
  'Show # $type->currency $tier->t1',
  '\tBaseType == "Divine Orb"',
  '\tSetFontSize 45',
  '',
  'Show # $type->currency $tier->t2',
  '\tBaseType == "Chaos Orb"',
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

// A share code's step look with a map icon colour the game doesn't have: it
// passes the share code's checks (strings, no quotes) but the game refuses
// "MinimapIcon 1 Mauve Star".
const badLook = { 'currency|t1': { icon: { size: 1, color: 'Mauve', shape: 'Star' } } }

async function storeWith (state: Poe2LootState) {
  const s = reactive(state) as Poe2LootState
  const store = useLoot2(() => s)
  await store.load()
  return { s, store }
}

describe('PoE 2 filter checked before it is written', () => {
  it('a look the game would refuse is not written, and the error names the rule', async () => {
    const { store } = await storeWith(normalizePoe2Loot({ ...defaultPoe2Loot(), looks: badLook }))
    expect(store.doc.value!.blocks[0].actions.find(a => a.key === 'MinimapIcon')?.args).toEqual(['1', 'Mauve', 'Star'])
    expect(await store.save()).toBeNull()
    expect(sent.writes).toHaveLength(0)
    expect(store.error.value).toMatch(/the game would reject it: .*minimap colour "Mauve"/)
  })

  it('the offline copy is checked too', async () => {
    const { store } = await storeWith(normalizePoe2Loot({ ...defaultPoe2Loot(), looks: badLook }))
    expect(await store.exportNoApp()).toBeNull()
    expect(sent.writes).toHaveLength(0)
  })

  it('a good look is written as before', async () => {
    const { store } = await storeWith(normalizePoe2Loot({ ...defaultPoe2Loot(), looks: { 'currency|t1': { icon: { size: 1, color: 'Red', shape: 'Star' } } } }))
    expect(await store.save()).toEqual({ created: false })
    expect(sent.writes).toHaveLength(1)
    expect(store.error.value).toBeNull()
  })
})

describe("NeverSink's real PoE 2 files pass the check after the 1.0 name pass", () => {
  const DIR = path.join(__dirname, '../../../../testing/fixtures/filters/neversink2')
  filterNames.value = readFilterNames(JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/filter-names.json'), 'utf8')))
  afterAll(() => { filterNames.value = null })
  for (const f of fs.readdirSync(DIR).filter(n => n.endsWith('.gz')).sort()) {
    it(f, () => {
      const doc = applyEdits2(parseFilter(zlib.gunzipSync(fs.readFileSync(path.join(DIR, f))).toString('utf8')), defaultPoe2Loot())
      expect(validateFilter(doc).map(p => p.message)).toEqual([])
    })
  }
})
