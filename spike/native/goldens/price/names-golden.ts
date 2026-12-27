// Shared by price-names-poe1.golden.ts and price-names-poe2.golden.ts: the
// name today's app gives each search in the player's own price checks
// (woke-docs/price-log), for every item text of the search goldens.
//
// Not to be made again: these are the names of checks made up to 2.0.1, whose
// searches had "collapse" in them. request.ts doesn't send that now, but a
// player's checks are kept under these names.
//
// One line per item text: { text, names: [[preset id, name]] }.
import fs from 'fs'
import path from 'path'
import { gzipSync, gunzipSync } from 'zlib'
import { parseClipboard } from '@/parser'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { loadWantedMods } from '@/web/price-check/filters/wanted-mods'
import { applyTickPrefs } from '@/web/woke/price-insight/tick-prefs'
import { applyMagicBase } from '@/web/woke/price-insight/magic-base'
import { loadImplicitTable } from '@/web/woke/price-insight/eldritch-listing'
import { searchLogKey } from '@/web/woke/price-insight/useCheckLog'
import type { Game } from './price-golden'

const PLAIN = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api', activateStockFilter: false, searchStatRange: 10, useEn: false }

export async function writeNames (game: Game) {
  await loadWantedMods()
  await loadImplicitTable()
  const { log, warn } = console
  console.log = console.warn = () => {}
  const texts = new Set(gunzipSync(fs.readFileSync(path.join(__dirname, `search-${game}.ndjson.gz`))).toString('utf-8').trim().split('\n').map(l => JSON.parse(l).text as string))
  const lines: string[] = []
  for (const text of texts) {
    const res = parseClipboard(text)
    if (res.isErr()) continue
    try {
      const made = createPresets(res.value, PLAIN as any)
      for (const p of made.presets) if (p.id !== 'filters.preset_bulk') applyTickPrefs(p.stats)
      applyMagicBase(res.value, made.presets)
      lines.push(JSON.stringify({ text, names: made.presets.map(p => [p.id, searchLogKey('Standard', p.filters, p.stats)]) }))
    } catch { /* today's app can't search it either */ }
  }
  console.log = log
  console.warn = warn
  expect(lines.length).toBeGreaterThan(300)
  fs.writeFileSync(path.join(__dirname, `names-${game}.ndjson.gz`), gzipSync(lines.join('\n') + '\n', { level: 9 }))
}
