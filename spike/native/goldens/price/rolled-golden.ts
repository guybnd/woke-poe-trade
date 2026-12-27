// Shared by price-rolled-poe1 and -poe2: every rolled unique checked by name with its
// Unidentified chip clicked off, through today's own swap (rolled-unique-swap.ts).
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { ITEM_BY_REF, isPoe2Data } from '@/assets/data'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
import { swapRolledUnique } from '@/web/woke/price-insight/rolled-unique-swap'
import { VARIABLE_ITEMS } from '@/web/woke/shared/unid-prices'
import { virtualUnique } from '@/web/woke/ui/tooltip/item-menu-logic'

export async function writeRolled (game: 'poe1' | 'poe2') {
  const lines: string[] = []
  for (const name of VARIABLE_ITEMS) {
    for (const info of ITEM_BY_REF('UNIQUE', name) ?? []) {
      const item = await swapRolledUnique(virtualUnique(info))
      if (!item) throw new Error(`${name} doesn't swap`)
      const made = createPresets(item, { league: 'Mirage', merchantOnly: true, currency: null, collapseListings: 'api', activateStockFilter: false, searchStatRange: 10, useEn: false })
      const p = made.presets.find(x => x.id === made.active)!
      const body = createTradeRequest(p.filters, p.stats)
      lines.push(JSON.stringify({
        name, base: info.unique!.base, unticked: !!item.unidUnticked, mods: item.newMods.flatMap(m => m.stats.map(s => [s.stat.ref, s.roll?.value ?? null])),
        rows: p.stats.map(s => [s.statRef, !!s.disabled]), search: isPoe2Data() ? toPoe2Request(body as any) : body
      }))
    }
  }
  if (!lines.length) throw new Error('none')
  fs.writeFileSync(path.join(__dirname, `rolled-${game}.ndjson.gz`), gzipSync(lines.join('\n') + '\n', { level: 9 }))
}
