// Shared by price-worth-poe1.golden.ts and price-worth-poe2.golden.ts: what each
// mod of an item is worth and what "By value" then does to every row. The
// answers poeprices.info and a price search would give are made up from the item.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { parseClipboard } from '@/parser'
import { createPresets } from '@/web/price-check/filters/create-presets'
import type { FilterOrGroup } from '@/web/price-check/filters/interfaces'
import { applyValueChanges, estimateWorth, valueChanges, worthBand } from '@/web/woke/price-insight/mod-worth'
import type { WorthInput } from '@/web/woke/price-insight/mod-worth'
import { DEFAULT_SEED } from '@/web/woke/price-insight/seed'
import { fixture, fixtureFiles } from '../../../../renderer/test/helpers/game-data'

const num = (v: unknown) => typeof v === 'number' ? v : null

export function writeWorth (game: 'poe1' | 'poe2') {
  const dirs = game === 'poe1' ? ['items', 'items-new-league'] : ['poe2']
  const lines: string[] = []
  for (const id of dirs.flatMap(d => fixtureFiles(d, '.txt').map(f => `${d}/${f}`))) {
    const text = fixture(id)
    const res = parseClipboard(text)
    if (res.isErr()) continue
    const item = res.value
    const made = (): FilterOrGroup[] => {
      const p = createPresets(item, { league: 'Mirage', merchantOnly: true, currency: null, collapseListings: 'api', activateStockFilter: false, searchStatRange: 10, useEn: false })
      const stats = p.presets.find(x => x.id === p.active)!.stats
      for (const s of stats) if (!s.group && !s.hidden) s.disabled = false
      return stats
    }
    if (!made().length) continue
    // The item's own lines, each with a share of the price; every fourth is one no row has.
    const explanation = item.rawText.split(/\r?\n/).filter(l => /\d/.test(l) && !l.includes(':')).slice(0, 12)
      .map((l, i) => ({ name: i % 4 === 3 ? `Something else ${i}` : `${l} (pseudo)`, contrib: [31, 12, 2, 7, 40][i % 5] }))
    const refs = made().flatMap(s => s.group ? [] : [s.statRef])
    const inputs: Array<Omit<WorthInput, 'seed'>> = [
      {},
      { fair: 240 },
      { explanation, fair: 37.5 },
      { measured: refs.slice(0, 3).map((statRef, i) => ({ statRef, share: [0.4, null, 0.02][i] })), explanation: explanation.slice(1, 3), fair: 12 }
    ]
    const cases = inputs.map(input => {
      const stats = made()
      const worth = estimateWorth(stats, { ...input, seed: DEFAULT_SEED })
      applyValueChanges(stats, valueChanges(stats, worth))
      return {
        input,
        worth: Array.from(worth.values()).map(w => [w.statRef, w.share, w.chaos, w.source, worthBand(w)]),
        rows: stats.map(s => s.group ? null : [s.disabled, num(s.roll?.min), num(s.roll?.max)])
      }
    })
    lines.push(JSON.stringify({ id, text, cases }))
  }
  fs.writeFileSync(path.join(__dirname, `worth-${game}.ndjson.gz`), gzipSync(lines.join('\n') + '\n', { level: 9 }))
  console.log(`${game}: ${lines.length} items`)
}
