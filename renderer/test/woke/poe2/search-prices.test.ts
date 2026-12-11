// Ctrl+Space's prices in PoE 2 (parity audit CS-1/CS-2): the saved snapshots
// are PoE 1's, so the palette reads the poe.ninja prices loaded this session.
// An omen or essence row then shows its price, as PoE 1's rows do.
import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { loadPoe2Overviews, type DaysStore } from '@/web/background/poe2/ninja'
import { namespaceForType, slugForType } from '@/web/woke/market/types'
import type { DenseChunk } from '@/web/woke/market/parse'
import { loadedSnapshot, namesInPriceList, snapshotPrice } from '@/web/woke/search/game-snapshot'
import { omenLookup, readOmens } from '@/web/woke/search/poe2/omens'
import { essenceLookup, readEssences } from '@/web/woke/search/poe2/essences'
import { currencyConversions } from '@/web/woke/search/conversions'
import { searchLists, searchListsRead, type SearchWidget } from '@/web/woke/search/widget'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const DATA = join(__dirname, '../../../public/data/poe2')
const items = readFileSync(join(DATA, 'en/items.ndjson'), 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l))
const text = JSON.parse(readFileSync(join(DATA, 'item-text.json'), 'utf8')).stackables as Record<string, { text?: string }>

// poe.ninja's PoE 2 replies: 1 div = 300 ex = 40 c. Omens are in Ritual.
const core = { primary: 'divine', rates: { chaos: 40, exalted: 300 } }
const exchange = (rows: Array<[string, number]>) => ({ core, items: rows.map(([name], i) => ({ id: `i${i}`, name })), lines: rows.map(([, v], i) => ({ id: `i${i}`, primaryValue: v })) })
const REPLIES: Record<string, unknown> = {
  Currency: exchange([['Divine Orb', 1], ['Exalted Orb', 1 / 300], ['Chaos Orb', 1 / 40]]),
  Ritual: exchange([['Omen of Dextral Exaltation', 0.5]]),
  Essences: exchange([['Greater Essence of the Body', 0.1]])
}
async function get (url: string) {
  const type = new URL(`https://${url}`).searchParams.get('type')!
  return REPLIES[type] ? new Response(JSON.stringify(REPLIES[type])) : new Response('nope', { status: 503 })
}
const store: DaysStore = { load: () => null, save: () => {} }
// The blob as background/Prices.ts splits it for the Market (market/hook.ts).
function chunksOf (blob: string): DenseChunk[] {
  return blob.split('{"type":"').slice(1).map(part => {
    const type = part.slice(0, part.indexOf('"'))
    return { ns: namespaceForType(type), url: slugForType(type), lines: `{"type":"${part}` }
  })
}

async function poe2Context (): Promise<LookupContext> {
  const blob = await loadPoe2Overviews('Conquerors of Wraeclast', get, store, Date.UTC(2026, 11, 20), async () => null)
  const snap = loadedSnapshot({ leagueId: 'Conquerors of Wraeclast', chunks: chunksOf(blob), at: 0 })!
  return { price: snapshotPrice(snap.items), items: snap.items, tools: new Set(), divine: snap.divine, now: 0, league: null }
}

describe('PoE 2 Ctrl+Space prices', () => {
  it('builds a snapshot from the loaded poe.ninja prices, with the divine', async () => {
    expect(loadedSnapshot(null)).toBeNull()
    const ctx = await poe2Context()
    expect(ctx.divine).toBe(40)
    expect(ctx.items.find(i => i.name === 'Omen of Dextral Exaltation')?.chaos).toBe(20)
  })

  it('shows no prices from another league (a league of day-one stand-ins emits none)', async () => {
    const blob = await loadPoe2Overviews('Standard', get, store, Date.UTC(2026, 11, 20), async () => null)
    const last = { leagueId: 'Standard', chunks: chunksOf(blob), at: 0 }
    expect(loadedSnapshot(last, 'Conquerors of Wraeclast')).toBeNull()
    expect(loadedSnapshot(last, 'Standard')?.items.length).toBeGreaterThan(0)
  })

  it('a priced item still shows in the item list while the PoE 2 item cards load', async () => {
    const ctx = await poe2Context()
    expect(namesInPriceList(ctx.items, true).size).toBe(0)
    // PoE 1 leaves out what its price list shows, as before.
    expect(namesInPriceList(ctx.items, false).has('Omen of Dextral Exaltation')).toBe(true)
  })

  it('an omen row shows its price', async () => {
    const ctx = await poe2Context()
    const look = omenLookup(readOmens(items, n => text[n]?.text))
    const rows = look('dextral', ctx).flatMap(c => c.sections.flatMap(s => s.rows ?? []))
    expect(rows.find(r => r.label === 'Omen of Dextral Exaltation')?.chaos).toBe(20)
  })

  it('an essence row shows its price', async () => {
    const ctx = await poe2Context()
    const look = essenceLookup(readEssences(text))
    const body = look('life boots', ctx).find(c => c.name === 'Essence of the Body on Boots')!
    expect(body.sections[0].rows!.find(r => r.label === 'Greater Essence of the Body')?.chaos).toBe(4)
  })

  it('a currency\'s conversions are in exalts, as the PoE 2 Market shows them', async () => {
    const ctx = await poe2Context()
    const exalt = ctx.price('Exalted Orb')!
    const omen = ctx.price('Omen of Dextral Exaltation')!
    const conv = currencyConversions('Omen of Dextral Exaltation', omen, ctx.divine, exalt)!
    // 1 omen = 0.5 div = 150 ex.
    expect(conv.rows[0].chaos).toBeCloseTo(150, 2)
    expect(conv.rows[0].div).toBeCloseTo(0.5, 5)
  })
})

describe('Ctrl+Space lists per game (CS-8)', () => {
  it('PoE 2 keeps its own saved, recent and pins; PoE 1 keeps the window\'s', () => {
    const w = { wmType: 'search', recent: [{ type: 'Currency', name: 'Mirror of Kalandra' }] } as unknown as SearchWidget
    expect(searchListsRead(w, false).recent).toEqual([{ type: 'Currency', name: 'Mirror of Kalandra' }])
    expect(searchListsRead(w, true).recent).toBeUndefined()
    searchLists(w, true).recent = [{ type: 'ITEM', name: 'Omen of Dextral Exaltation' }]
    expect(w.poe2?.recent).toEqual([{ type: 'ITEM', name: 'Omen of Dextral Exaltation' }])
    expect(w.recent).toEqual([{ type: 'Currency', name: 'Mirror of Kalandra' }])
    expect(searchLists(w, false)).toBe(w)
  })

  it('PoE 2 keeps the typed and Saved searches it made before it had its own lists', () => {
    const w = {
      wmType: 'search',
      queries: ['dextral', 'life boots'],
      saved: [{ q: 'burial bog' }, { type: 'Currency', name: 'Mirror of Kalandra' }],
      recent: [{ type: 'Currency', name: 'Divine Orb' }]
    } as unknown as SearchWidget
    expect(searchListsRead(w, true).queries).toEqual(['dextral', 'life boots'])
    expect(searchListsRead(w, true).saved).toEqual([{ q: 'burial bog' }])
    const mine = searchLists(w, true)
    expect(mine.queries).toEqual(['dextral', 'life boots'])
    expect(mine.saved).toEqual([{ q: 'burial bog' }])
    // PoE 1's item lines stay PoE 1's, and its own lists are untouched.
    expect(mine.recent).toBeUndefined()
    mine.queries!.unshift('exalted')
    expect(w.queries).toEqual(['dextral', 'life boots'])
    expect(w.saved).toHaveLength(2)
  })
})
