// A PoB 2 item's socketed runes, enchants and granted skill in the price
// check. Real items from testing/fixtures/pob-poe2.
import fs from 'fs'
import path from 'path'
import { beforeAll, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { parseClipboard } from '@/parser'
import { parseItem } from '../../helpers/game-data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { parseBuild } from '../../../../main/src/woke/pob-parse'
import { pobItemText } from '@/web/woke/pob-builds/item-text'
vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }
const DIR = path.resolve(__dirname, '../../../../testing/fixtures/pob-poe2')
const read = (file: string) => parseBuild(fs.readFileSync(path.join(DIR, file), 'utf8'))
const build = read('Flameblast Gemling.xml')
const text = (slot: string) => pobItemText(build.itemSets[0].slots.find(s => s.slot === slot)!.item)
const elemental = (t: string) => {
  const { presets, active } = createPresets(parseItem(t), OPTS)
  const row = presets.find(p => p.id === active)!.stats.filter(f => 'tradeId' in f).find(f => f.tradeId[0] === 'pseudo.pseudo_total_elemental_resistance')
  return { on: row?.disabled === false, min: row?.roll?.min }
}
// The same gloves as the game copies them: rune lines in their own section.
const RUNES = ['Bonded: +20 to maximum Life', 'Bonded: +20 to maximum Mana', '+18% to Lightning Resistance']
const asCopied = () => {
  const t = text('Gloves')
  const kept = t.split('\n').filter(l => !RUNES.includes(l.replace(/ \((?:rune|enchant)\)$/, '')) && l !== '{ Implicit Modifier }').join('\n').replace('--------\n--------\n', '--------\n')
  return kept.replace(/(Item Level: \d+\n--------\n)/, `$1${RUNES.map(l => `${l} (rune)`).join('\n')}\n--------\n`)
}

beforeAll(async () => { Data.useGameData('poe2'); await Data.init('en'); useGameReader(POE2_READER) })

it('copied in game, the rune is a rune and stays out of the total', () => {
  expect(parseItem(asCopied()).runeMods).toEqual(RUNES)
  expect(elemental(asCopied())).toEqual({ on: true, min: 47 })
})
it('a PoB item\'s rune lines are read as runes', () => {
  expect(parseItem(text('Gloves')).runeMods).toEqual(RUNES)
})
it('a PoB item asks for the same total resistance as the copied item', () => {
  expect(elemental(text('Gloves'))).toEqual(elemental(asCopied()))
})
it('a corruption enchant is an enchant, not an implicit', () => {
  // {enchant}+29 to Spirit on Decree of Acuity.
  const stat = parseItem(text('Helmet')).statsByType.find(s => s.stat.ref === '# to Spirit')!
  expect(stat.type).toBe('enchant')
})
it('a twice corrupted item searches as a corrupted one does, not "not corrupted"', () => {
  const helmet = build.itemSets[0].slots.find(s => s.slot === 'Helmet')!.item
  expect(helmet.mods).not.toContain('Twice Corrupted')
  const parsed = parseItem(pobItemText(helmet))
  expect(parsed).toMatchObject({ isCorrupted: true, isTwiceCorrupted: true, unknownModifiers: [] })
  const { presets, active } = createPresets(parsed, OPTS)
  const once = createPresets(parseItem(pobItemText(helmet).replace('Twice Corrupted', 'Corrupted')), OPTS)
  const search = presets.find(p => p.id === active)!.filters.corrupted!.search
  expect(search).not.toBe('not-corrupted')
  expect(search).toBe(once.presets.find(p => p.id === once.active)!.filters.corrupted!.search)
})
it('a sanctified item reads as one, as its game copy does', () => {
  expect(parseItem(text('Weapon 1'))).toMatchObject({ isSanctified: true, unknownModifiers: [] })
})
it('every item of every build reads its runes, enchants and granted skill as those', () => {
  const items = fs.readdirSync(DIR).filter(f => f.endsWith('.xml')).flatMap(f => read(f).itemSets).flatMap(s => s.slots.map(x => x.item))
  const seen = { rune: 0, enchant: 0, skill: 0 }
  for (const item of items) {
    const of = (kind: string) => item.implicits.filter((_, i) => item.implicitKinds?.[i] === kind)
    const r = parseClipboard(pobItemText(item))
    if (r.isErr()) {
      // The test character's grafts and a base from an older patch.
      expect(r.error, item.name).toBe('item.unknown')
      continue
    }
    const got = r.value
    expect(got.runeMods ?? [], item.name).toEqual(of('rune'))
    const skills = item.implicits.filter(l => l.startsWith('Grants Skill: '))
    expect(got.unknownModifiers.map(m => m.text).filter(t => /^Grants Skill|\((rune|enchant)\)$/.test(t)), item.name).toEqual([])
    seen.rune += of('rune').length
    seen.enchant += of('enchant').length
    seen.skill += skills.length
  }
  expect(seen.rune).toBeGreaterThan(10)
  expect(seen.enchant).toBeGreaterThan(0)
  expect(seen.skill).toBeGreaterThan(0)
})
