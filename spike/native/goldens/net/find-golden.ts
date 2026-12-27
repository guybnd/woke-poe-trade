// Shared by net-find-poe1.golden.ts and net-find-poe2.golden.ts: what All
// tools' find box lists today for the prices of net-<game>.ndjson.gz.
//   sh run.sh find-poe1 | find-poe2
import fs from 'fs'
import path from 'path'
import { gunzipSync, gzipSync } from 'zlib'
import { SKIPPED_TYPES } from '@/web/woke/market/types'
import type { PriceItem } from '@/web/woke/market/types'
import { searchPrices } from '@/web/woke/search/search'

const read = (game: string) => gunzipSync(fs.readFileSync(path.join(__dirname, `net-${game}.ndjson.gz`))).toString('utf-8').split('\n').filter(Boolean).map(l => JSON.parse(l))

export function writeFindGoldens (game: 'poe1' | 'poe2') {
  const book = read(game).find(l => l.f === 'book')
  if (!book) throw new Error(`no prices in net-${game}.ndjson.gz`)
  const items: PriceItem[] = []
  for (const part of (book.i.text as string).split('{"type":"').slice(1)) {
    const type = part.slice(0, part.indexOf('"'))
    // What is only looked up by name isn't in the list (Prices.ts).
    if (SKIPPED_TYPES.has(type) || ['ClusterJewel', 'ValdoMap', 'ImbuedGem'].includes(type) || part.startsWith(`${type}","est":1,`)) continue
    for (const m of part.matchAll(/\{"name":[^}]*\}/g)) {
      const row = JSON.parse(m[0])
      items.push({ type, name: row.name, variant: row.variant ?? '', chaos: row.chaos } as PriceItem)
    }
  }
  const names = [...new Set(items.map(i => i.name))]
  const queries = new Set(['', 'a', 'or', 'orb', 'MAGE', ' the  ', 'kaoms', 'of the', 'nothing like it'])
  for (const [i, name] of names.entries()) {
    if (i % Math.ceil(names.length / 150)) continue
    const words = name.split(' ')
    for (const q of [name, name.slice(0, 4), name.slice(2, 6), words.at(-1)!, words.map(w => w.slice(0, 3)).reverse().join(' '), name.toUpperCase().replace(/'/g, '’')]) queries.add(q)
  }
  const cases = [...queries].map(q => ({ q, found: searchPrices(items, q, { limit: 5 }).map(g => ({ type: g.type, name: g.name, prices: g.variants.map(v => [v.variant, v.chaos]) })) }))
  fs.writeFileSync(path.join(__dirname, `net-find-${game}.json.gz`), gzipSync(JSON.stringify(cases), { level: 9 }))
}
