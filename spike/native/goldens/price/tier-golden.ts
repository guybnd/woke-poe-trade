// The tier table a mod row shows on hover, for every row of every real item.
//
// One line per item: { id, text, presets: [[preset id, [[row, tip | null], ...]]] }, rows numbered
// with a group's own rows after it.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { parseClipboard } from '@/parser'
import { createPresets } from '@/web/price-check/filters/create-presets'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { loadWantedMods } from '@/web/price-check/filters/wanted-mods'
import { loadImplicitTable } from '@/web/woke/price-insight/eldritch-listing'
import { modTipFor } from '@/web/woke/price-insight/mod-tip'
import { mayHaveTiers } from '@/web/woke/price-insight/mod-tip-hover'
import { tierDataSoon } from '@/web/woke/price-insight/tier-ladder'
import { fixture } from '../../../../renderer/test/helpers/game-data'
import { FILES, attempt, type Game } from './price-golden'

export async function writeTiers (game: Game) {
  await loadWantedMods()
  await loadImplicitTable()
  if (!await tierDataSoon(60_000)) throw new Error('no tier data')
  const lines: string[] = []
  let rows = 0
  let tips = 0
  for (const id of FILES[game]()) {
    const text = fixture(id)
    const res = parseClipboard(text)
    if (res.isErr()) continue
    const item = res.value
    const made = attempt(() => createPresets(item, { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api', activateStockFilter: false, searchStatRange: 10, useEn: false }))
    if ('throws' in made) continue
    const presets = []
    for (const p of made.presets) {
      const all = p.stats.flatMap(s => s.group ? [s.meta, ...s.stats] : [s]) as StatFilter[]
      const out: unknown[] = []
      for (const [i, f] of all.entries()) {
        if (!mayHaveTiers(f)) continue
        rows++
        const tip = await modTipFor(item, f)
        if (tip) tips++
        out.push([i, tip])
      }
      presets.push([p.id, out])
    }
    lines.push(JSON.stringify({ id, text, presets }))
  }
  fs.writeFileSync(path.join(__dirname, `tiers-${game}.ndjson.gz`), gzipSync(lines.join('\n') + '\n', { level: 9 }))
  console.log(`${game}: ${lines.length} items, ${rows} rows, ${tips} tables`)
}
