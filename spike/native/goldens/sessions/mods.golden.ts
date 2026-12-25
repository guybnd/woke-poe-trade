// The mods of maps: copied ones, and the game's own list with misread letters.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { vi } from 'vitest'
import { FIXTURES } from '../../../../renderer/test/helpers/game-data'
import { random } from './made'

vi.mock('@/web/Config', () => ({ beforeQuitSave: new Set(), AppConfig: () => ({}) }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async () => null }))

import * as Data from '@/assets/data'
import { parseClipboard } from '@/parser'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { checkFromItem } from '@/web/woke/death-recap/store'
import { cleanUnknown } from '@/web/woke/death-recap/poe2/rules'
import { parseAreaModLines } from '@/web/woke/death-recap/area-list'
import { TooltipMatcher } from '@/web/woke/map-mods/tooltip-parse'
import { allAreaMods } from '@/web/woke/map-mods/data'

it('writes the mods golden', async () => {
  const out: string[] = []
  const texts: string[] = []
  const dirs = [FIXTURES, ...fs.readdirSync(FIXTURES, { recursive: true, withFileTypes: true }).filter(d => d.isDirectory()).map(d => path.join(d.parentPath ?? (d as any).path, d.name))]
  for (const d of dirs) for (const f of fs.readdirSync(d)) {
    if (!f.endsWith('.txt')) continue
    const t = fs.readFileSync(path.join(d, f), 'utf-8').replace(/\r\n/g, '\n')
    if (/^Item Class: (Maps|Waystones)/.test(t)) texts.push(t)
  }
  for (const game of ['poe1', 'poe2'] as const) {
    Data.useGameData(game)
    await Data.init()
    if (game === 'poe2') useGameReader(POE2_READER)
    for (const text of texts.filter(t => t.startsWith(game === 'poe2' ? 'Item Class: Waystones' : 'Item Class: Maps'))) {
      const item = parseClipboard(text).unwrapOr(null)
      const c = item && checkFromItem(item, 5)
      if (c && game === 'poe2') c.unknown = c.unknown.map(cleanUnknown)
      out.push(JSON.stringify({ game, text, check: c }))
    }
    if (game === 'poe2') continue
    const all = allAreaMods()
    out.push(JSON.stringify({ all }))
    const r = random(5)
    const matcher = new TooltipMatcher(all)
    const spoil = (s: string) => [...s].map(c => r.rnd() < 0.02 ? r.one(['', 'l', 'rn', 'O', c.toUpperCase()]) : c).join('')
    const other = ['Item Quantity: +87%', '61% increased Atlas Drops in this Area', '30% increased Pack Size', 'Area is corrupted', 'Map Tier: 16', 'Monster Level: 83', 'Area is Influenced by The Elder', 'Players something else entirely now', 'Twilight Strand', '']
    for (let i = 0; i < 500; i++) {
      const lines = Array.from({ length: 1 + r.upto(9) }, () => r.rnd() < 0.25 ? r.one(other) : r.one(all)).flatMap(m => m.replace(/#/g, () => String(r.one([5, 12, 35, 100]))).split('\n')).map(l => r.rnd() < 0.7 ? spoil(l) : l)
      out.push(JSON.stringify({ lines, read: parseAreaModLines(lines, matcher) }))
    }
  }
  fs.writeFileSync(path.join(__dirname, 'mods.ndjson.gz'), gzipSync(out.join('\n') + '\n', { level: 9 }))
  setTimeout(() => process.exit(0), 100).unref()
})
