// Shared by chips-poe1.golden.ts and chips-poe2.golden.ts: which mods a Harvest
// swap can change and the searches for each, a Chronicle's rooms, an Inscribed
// Ultimatum's deal and a Viscera's versions. Everything is the app's own code.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { parseClipboard } from '@/parser'
import { isPoe2Data } from '@/assets/data'
import { createPresets } from '@/web/price-check/filters/create-presets'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
import { detectSwaps } from '@/web/woke/harvest-swap/detect'
import { buildSwapRequest } from '@/web/woke/harvest-swap/search'
import { KEY_LABEL } from '@/web/woke/harvest-swap/families'
import { myTempleState, openRooms, roomStat, stripRooms, tickedRooms, toggleMyTemple } from '@/web/woke/special-items/temple'
import { readUltimatum } from '@/web/woke/special-items/ultimatum'
import { heldTier, otherTierText } from '@/web/woke/wickerman/viscera'
import { fixture, fixtureFiles } from '../../../../renderer/test/helpers/game-data'

const LEAGUE = 'Mirage'
const ALL_ON = { on: { res: true, maxRes: true, eleDamage: true, flatDamage: true, attribute: true } } as any
/** A made-up price for a room, the same on both sides: every third has none. */
export const roomPrice = (name: string) => name.length % 3 === 0 ? null : name.length * 7 % 90 + 1
const ALL_ROOMS = [5, 8, 12, 9, 60, 7]

const plain = (body: unknown) => JSON.parse(JSON.stringify(isPoe2Data() ? toPoe2Request(body as any) : body))

export function writeChips (game: 'poe1' | 'poe2') {
  const dirs = game === 'poe1' ? ['items', 'items-new-league'] : ['poe2']
  const viscera = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../../renderer/public/data/league/viscera.json'), 'utf-8')).viscera
  const lines: string[] = []
  for (const id of dirs.flatMap(d => fixtureFiles(d, '.txt').map(f => `${d}/${f}`))) {
    const text = fixture(id)
    const res = parseClipboard(text)
    if (res.isErr()) continue
    const item = res.value
    const made = () => {
      const p = createPresets(item, { league: LEAGUE, merchantOnly: true, currency: null, collapseListings: 'api', activateStockFilter: false, searchStatRange: 10, useEn: false })
      return p.presets.find(x => x.id === p.active)!
    }
    const { filters, stats } = made()
    // A resistance only counts while ticked.
    for (const s of stats) if (!s.group && !s.hidden) s.disabled = false
    const swaps = detectSwaps(item, stats, ALL_ON).map(c => ({
      row: stats.indexOf(c.filter),
      from: KEY_LABEL[c.from],
      to: c.targets.map(k => KEY_LABEL[k]),
      both: c.randomTarget,
      any: plain(buildSwapRequest(filters, stats, c, 'any')),
      one: plain(buildSwapRequest(filters, stats, c, c.targets[0]))
    }))
    let rooms
    if (item.info.refName === 'Chronicle of Atzoatl') {
      const p = made()
      const rows = stripRooms(openRooms(item), roomPrice, ALL_ROOMS, p.stats as StatFilter[])
      const before = myTempleState(rows)
      const after = toggleMyTemple(rows)
      const ticked = tickedRooms(rows)
      rooms = {
        list: rows.map(r => [r.name, r.chaos, r.important, !!r.filter]), before, after,
        ticked: ticked.map(r => r.name), search: plain(createTradeRequest(p.filters, ticked.map(roomStat)))
      }
    }
    const deal = item.info.refName === 'Inscribed Ultimatum' && !isPoe2Data() ? readUltimatum(item.rawText) : undefined
    const v = viscera.find((v: any) => v.name.toLowerCase() === item.info.refName.toLowerCase())
    let versions
    if (v) {
      const own = item.rawText.split(/\r?\n/).map(l => l.trim()).filter(l => l && l !== '--------')
      const at = own.findIndex(l => l.startsWith('Item Class:'))
      const held = heldTier(v, own[own[at + 1]?.startsWith('Rarity:') ? at + 2 : at + 1], own)
      versions = { held, others: held === null ? null : v.tiers.map((_: unknown, i: number) => otherTierText(v, item.rawText, held, i)) }
    }
    if (swaps.length || rooms || deal || versions) lines.push(JSON.stringify({ id, text, swaps, rooms, deal, versions }))
  }
  fs.writeFileSync(path.join(__dirname, `chips-${game}.ndjson.gz`), gzipSync(lines.join('\n') + '\n', { level: 9 }))
  console.log(`${game}: ${lines.length} items`)
}
