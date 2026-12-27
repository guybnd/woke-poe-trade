// What today's app writes for each Viscera version: as another version of a copied one, advanced or plain,
// and by its name alone. The Rust side: crates/net/tests/viscera.rs and crates/search/tests/all/viscera.rs.
//   sh run.sh viscera-poe1
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import * as Data from '@/assets/data'
import { otherTierText, tierItemName, visceraItemText } from '@/web/woke/wickerman/viscera'
import type { Viscera } from '@/web/woke/wickerman/viscera'

vi.mock('@/web/background/IPC', () => import('./net-mocks').then(m => m.ipc))
vi.mock('@/web/Config', () => import('./net-mocks').then(m => m.config))
vi.mock('@/web/woke/app/live-data', () => ({ dataFileUrl: (f: string) => f, onSharedDataChange: () => () => {} }))

const RANGE = /(-?)\((-?[\d.]+)-(-?[\d.]+)\)/g

it('writes the Viscera goldens', async () => {
  Data.useGameData('poe1')
  await Data.init()
  const file = path.resolve(__dirname, '../../../../renderer/public/data/league/viscera.json')
  const { viscera } = JSON.parse(fs.readFileSync(file, 'utf8')) as { viscera: Viscera[] }
  const cases = viscera.map(v => ({
    name: v.name,
    alone: v.tiers.map((_, i) => visceraItemText(v, i)),
    others: v.tiers.flatMap((t, from) => [true, false].flatMap(advanced => {
      const held = t.text.replace(RANGE, (_, s: string, a: string, b: string) => `${s}${b}${advanced ? `(${s}${a}-${s}${b})` : ''}`)
      const raw = `Item Class: Viscera\n${tierItemName(v, from)}\n--------\n${v.slot}\n--------\n${advanced ? '{ Implicit Modifier }\n' : ''}${held}\n--------\nTake this to the Wickerman.`
      return v.tiers.map((_, to) => ({ raw, from, to, out: otherTierText(v, raw, from, to) }))
    }))
  }))
  fs.writeFileSync(path.join(__dirname, 'net-viscera-poe1.json.gz'), gzipSync(JSON.stringify(cases), { level: 9 }))
  console.log(cases.length, cases.reduce((n, c) => n + c.others.length, 0), 'null:', cases.reduce((n, c) => n + c.others.filter(o => o.out == null).length, 0))
})
