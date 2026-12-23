// Whole poe.ninja price loads, frozen, as the app downloads them: for tests of
// every tool that reads prices (price-readers.test.ts).
// - poe1: Covens, 2026-12-01 (drops/poe1-prices.json, 12,159 rows). Prices,
//   variants and how many of the 7 days are missing are real; the 7-day line
//   itself wasn't kept, so it is flat with that many gaps.
// - poe1-lines: Covens, 2026-12-20, fewer rows but with their real 7-day lines
//   (ninja-mod-keyed, ninja-picks-price).
// - poe2: poe.ninja's replies per category, and the last league's real
//   first-days prices (data/poe2/day1-prices.json) for the rest.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { vi } from 'vitest'
import type * as Ninja from '@/web/background/poe2/ninja'
import type { Day1Table2 } from '@/web/background/poe2/day1'
import { fixedPrices } from './drop-corpus'

const FIXTURES = join(__dirname, '../../../testing/fixtures')
const read = (file: string) => JSON.parse(readFileSync(join(FIXTURES, file), 'utf8'))

interface Row { name: string, variant?: string, chaos: number, graph: Array<number | null> }
const dense = (blocks: Map<string, Row[]>) =>
  `{"itemOverviews":[${[...blocks].map(([type, lines]) => JSON.stringify({ type, lines })).join(',')}]}`

function add (blocks: Map<string, Row[]>, type: string, row: Row) {
  const list = blocks.get(type)
  if (list) list.push(row)
  else blocks.set(type, [row])
}

function poe1 (): string {
  const blocks = new Map<string, Row[]>()
  for (const { type, name, variant, chaos, gaps = 0 } of fixedPrices().items) {
    const graph = Array.from({ length: 7 }, (_, i) => i < gaps ? null : 0)
    add(blocks, type, variant ? { name, variant, chaos, graph } : { name, chaos, graph })
  }
  return dense(blocks)
}

function poe1Lines (): string {
  const blocks = new Map<string, Row[]>()
  add(blocks, 'Currency', { name: 'Divine Orb', chaos: 180, graph: [0, 1, 2, 2, 3, 4, 5] })
  for (const file of ['ninja-mod-keyed', 'ninja-picks-price']) {
    for (const b of read(`${file}/covens-rows.json`).blocks) for (const l of b.lines) add(blocks, b.type, l)
  }
  return dense(blocks)
}

const POE2_REPLIES: Record<string, string> = {
  ...Object.fromEntries(['Currency', 'Runes', 'Forgemarks', 'UniqueWeapons', 'UniqueAccessories', 'UniqueFlasks', 'UniqueSanctumRelics'].map(t => [t, `poe2-ninja/${t}.json`])),
  ...Object.fromEntries(['Ritual', 'Expedition', 'Delirium', 'Fragments', 'Breach', 'Verisium', 'Abyss'].map(t => [t, `http/poe.ninja/poe2/1.0-${t.toLowerCase()}.json`]))
}

async function poe2 (): Promise<string> {
  const table = JSON.parse(readFileSync(join(__dirname, '../../public/data/poe2/day1-prices.json'), 'utf8')) as Day1Table2
  // The real reader, also where a test hands the app a ready-made load.
  const { loadPoe2Overviews } = await vi.importActual<typeof Ninja>('@/web/background/poe2/ninja')
  return await loadPoe2Overviews('Conquerors of Wraeclast', async url => {
    const file = POE2_REPLIES[new URL(`https://${url}`).searchParams.get('type')!]
    return file ? new Response(readFileSync(join(FIXTURES, file), 'utf8')) : new Response('', { status: 404 })
  }, { load: () => null, save: () => {} }, Date.parse('2026-12-17T12:00:00Z'), async () => table, async () => null)
}

export type FeedId = 'poe1' | 'poe1-lines' | 'poe2'
export const FEEDS: Record<FeedId, () => string | Promise<string>> = { 'poe1': poe1, 'poe1-lines': poe1Lines, 'poe2': poe2 }
