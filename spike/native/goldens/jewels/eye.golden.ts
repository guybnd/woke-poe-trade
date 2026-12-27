// What today's Watcher's Eye finder works out (PoE 1): its mods, and for picks of them the
// item for the price check and the trade site's question.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import * as Data from '@/assets/data'
import { WATCHERS_EYE, WE_AURAS, auraOfGem, clampMin, weItemText, weMods, weRowParts, weTradeQuery } from '@/web/woke/watchers-eye/mods'
import { weStatId } from '@/web/woke/watchers-eye/trade'

const PUBLIC = path.resolve(__dirname, '../../../../renderer/public')

let seed = 20261225
const below = (n: number) => { seed = (Math.imul(seed, 1103515245) + 12345) & 0x7fffffff; return Math.floor(seed / 0x80000000 * n) }

it('eye', async () => {
  await Data.init()
  const lines: string[] = JSON.parse(fs.readFileSync(path.join(PUBLIC, 'data/tips/uniques.json'), 'utf8'))[WATCHERS_EYE].v.flatMap((v: { e?: string[] }) => v.e ?? [])
  const mods = weMods(lines)
  const out: unknown[] = [['mods', null, mods.map(m => ({ id: m.id, aura: m.aura, line: m.line, ranges: m.ranges.map(r => [r.lo, r.hi]), tunable: m.tunable, stat: weStatId(m), parts: [weRowParts(m).text, weRowParts(m).range] }))]]
  out.push(['gems', [...WE_AURAS, 'Vaal Grace', ' Haste ', 'Fireball', 'Purity'], [...WE_AURAS, 'Vaal Grace', ' Haste ', 'Fireball', 'Purity'].map(auraOfGem)])
  // Every mod alone, then some together.
  const asks = mods.map(m => [{ id: m.id, min: null as number | null }])
  for (let i = 0; i < 400; i++) {
    asks.push(Array.from({ length: 1 + below(6) }, () => mods[below(mods.length)]).filter((m, i, all) => all.indexOf(m) === i).map(m => {
      const r = m.ranges[0]
      return { id: m.id, min: r && below(3) ? Math.round((r.lo + (r.hi - r.lo) * (below(140) - 20) / 100) * 10) / 10 : null }
    }))
  }
  for (const picks of asks) {
    const atLeast = below(2) ? 1 + below(3) : null
    out.push(['picks', { picks, atLeast }, { least: picks.map(p => clampMin(mods.find(m => m.id === p.id)!, p.min)), text: weItemText(mods, picks), query: weTradeQuery(mods, picks, weStatId, { atLeast, status: 'securable' }).query }])
  }
  fs.writeFileSync(path.join(__dirname, 'eye.ndjson.gz'), gzipSync(out.map(o => JSON.stringify(o)).join('\n') + '\n', { level: 9 }))
  console.log(`eye: ${out.length} answers`)
})
