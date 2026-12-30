// Precursor tablet drops: one stone box that heats up with the price, the
// mechanic on the outline and the rarity as the text, never quieter than
// size 40 with a medium map icon and game sound 5. PoE 1's
// filter has no Precursor tablets: its side is the last test, which checks
// PoE 1's looks didn't change.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import * as Data from '@/assets/data'
import { composeFilter } from '@/web/woke/loot-filter/compose'
import { DEFAULT_BUILD_RULES } from '@/web/woke/loot-filter/build-rules'
import { defaultPresets } from '@/web/woke/loot-filter/presets'
import { TABLET_GROUND, TABLET_LOOK, currencyLook } from '@/web/woke/loot-filter/loot-looks'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { ownTables2 } from '@/web/woke/loot-filter/own-lists2'
import * as ownRules from '@/web/woke/loot-filter/own-rules'
import { lookups2 } from '@/web/woke/loot-filter/prices2'
import { matchItem } from '@/web/woke/loot-filter/match'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { keepGameNames, readFilterNames } from '@/web/woke/loot-filter/poe2/filter-names'
import type { Poe2DataItem } from '@/web/woke/loot-filter/item-lists2'
import type { OwnTables } from '@/web/woke/loot-filter/own-lists'
import { fixture } from '../../helpers/game-data'

const DATA = path.join(__dirname, '../../../public/data/poe2')
const NAMES = readFilterNames(JSON.parse(fs.readFileSync(path.join(DATA, 'filter-names.json'), 'utf8')))!
const DAY1 = JSON.parse(fs.readFileSync(path.join(DATA, 'day1-prices.json'), 'utf8')) as { divineChaos: number, items: Array<[string, string, string, number]> }

let own: OwnTables
let items: Poe2DataItem[]
beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init()
  lootGame.value = 'poe2'
  items = [...Data.ITEMS_ITERATOR('"namespace":"')] as unknown as Poe2DataItem[]
  own = ownTables2(items, DAY1.items, ownRules)!
}, 60000)
afterAll(() => { lootGame.value = 'poe1' })

const UNIQUES = JSON.parse(fs.readFileSync(path.join(DATA, 'uniques.json'), 'utf8')) as { uniques: Record<string, { base: string, restricted?: true }> }
const restricted = (name: string) => Boolean(UNIQUES.uniques[name]?.restricted)

// poe.ninja as the day-one table has it, in chaos (lookups2 turns it into exalts).
function prices (uniqueEx: Record<string, number> = {}, itemEx: Record<string, number> = {}) {
  const div = new Map(DAY1.items.filter(r => !r[2]).map(r => [r[1], r[3]]))
  const chaos = (name: string) => div.has(name) ? div.get(name)! * DAY1.divineChaos : null
  const exaltDiv = div.get('Exalted Orb')!
  const exalt = exaltDiv * DAY1.divineChaos
  return lookups2({
    exalt,
    item: name => name in itemEx ? itemEx[name] * exalt : chaos(name),
    unique: name => name in uniqueEx ? uniqueEx[name] * exalt : chaos(name),
    uniquesOn: b => own.bases?.().get(b) ?? [],
    restricted
  })
}

function compose (level = '3-STRICT', uniqueEx: Record<string, number> = {}, tweak?: (p: ReturnType<typeof defaultPresets>) => void, itemEx: Record<string, number> = {}) {
  const p = defaultPresets()
  p.currency.on = true
  p.weights.on = true
  tweak?.(p)
  const l = prices(uniqueEx, itemEx)
  return composeFilter(`#TYPE: ${level}`, {
    presets: p,
    rules: [],
    edits: [],
    buildRules: { ...DEFAULT_BUILD_RULES },
    build: null,
    safetyNet: { on: true, minChaos: 20 },
    prices: { lookup: l.lookup, loot: l.loot, safety: null },
    dustList: null,
    heldBack: () => false,
    stackHeld: () => false,
    own,
    game: 'poe2',
    gameNames: d => keepGameNames(d, NAMES)
  })
}


const copy = (lines: string[]) => lines.join('\n')
const facts = (text: string, areaLevel = 80) => ({ ...itemFacts(text, null), areaLevel })
const plain = (cls: string, base: string) => copy([`Item Class: ${cls}`, 'Rarity: Normal', base, '--------', 'Item Level: 80'])
const TABLETS = ['Abyss Tablet', 'Breach Tablet', 'Delirium Tablet', 'Expedition Tablet', 'Irradiated Tablet', 'Overseer Tablet', 'Ritual Tablet', 'Temple Tablet']

const arg = (doc: ReturnType<typeof compose>['doc'], text: string, key: string) => matchItem(doc, facts(text)).final?.block.actions.find(a => a.key === key)?.args

describe('louder tablet drops (PoE 2)', () => {
  it('a cheap tablet of every mechanic drops at size 40, with its own outline, map icon and sound 5', () => {
    const doc = compose('3-STRICT', {}, undefined, Object.fromEntries(TABLETS.map(t => [t, 0.05]))).doc
    for (const t of TABLETS) {
      const m = TABLET_LOOK[t.split(' ')[0]]
      expect(m, t).toBeTruthy()
      expect(arg(doc, plain('Tablet', t), 'SetFontSize'), t).toEqual(['40'])
      expect(arg(doc, plain('Tablet', t), 'PlayAlertSound'), t).toEqual(['5', '250'])
      expect(arg(doc, plain('Tablet', t), 'MinimapIcon'), t).toEqual(['1', m.color, 'Kite'])
      expect(arg(doc, plain('Tablet', t), 'SetBorderColor')?.slice(0, 3), t).toEqual(m.rgb.map(String))
      // The game draws the rarity's colour where a rule sets none.
      expect(arg(doc, plain('Tablet', t), 'SetTextColor'), t).toBeUndefined()
      expect(TABLET_GROUND.map(g => g.map(String)), t).toContainEqual(arg(doc, plain('Tablet', t), 'SetBackgroundColor')?.slice(0, 3))
    }
    // Two mechanics, two colours.
    expect(arg(doc, plain('Tablet', 'Breach Tablet'), 'SetBorderColor')).not.toEqual(arg(doc, plain('Tablet', 'Ritual Tablet'), 'SetBorderColor'))
    // Real magic and rare tablets from the game take their base's look (the
    // game gives the filter the base; the test parser keeps a magic name whole).
    const magic = matchItem(doc, { ...facts(fixture('poe2/TabletMagic.txt')), baseType: 'Expedition Tablet' }).final?.block.actions
    expect(magic?.find(a => a.key === 'MinimapIcon')?.args).toEqual(['1', 'Orange', 'Kite'])
    expect(arg(doc, fixture('poe2/TabletRareRemnant.txt'), 'PlayAlertSound')).toEqual(['5', '250'])
  })

  it('a pricey tablet keeps its price step: a hotter box, the same outline', () => {
    const seen: string[] = []
    for (const ex of [2, 5, 10, 30, 100, 300]) {
      const doc = compose('3-STRICT', {}, undefined, { 'Breach Tablet': ex }).doc
      const b = matchItem(doc, facts(plain('Tablet', 'Breach Tablet'))).final?.block
      const get = (k: string) => b?.actions.find(x => x.key === k)?.args
      seen.push(`${ex}:${b?.tier}`)
      if (b?.tier !== 's3' && b?.tier !== 's4') continue
      expect(get('SetFontSize'), `${ex} ex`).toEqual([b.tier === 's3' ? '41' : '45'])
      expect(get('PlayAlertSound')?.[0], `${ex} ex`).toBe('3')
      expect(get('SetBorderColor')?.slice(0, 3), `${ex} ex`).toEqual(TABLET_LOOK.Breach.rgb.map(String))
      expect(get('SetTextColor'), `${ex} ex`).toBeUndefined()
      expect(get('SetBackgroundColor')?.slice(0, 3), `${ex} ex`).toEqual(TABLET_GROUND[b.tier === 's3' ? 2 : 3].map(String))
      expect(get('MinimapIcon'), `${ex} ex`).toEqual([b.tier === 's3' ? '1' : '0', 'Purple', 'Kite'])
    }
    expect(seen.some(x => /s[34]$/.test(x)), seen.join(' ')).toBe(true)
  })

  it('unique tablets keep the unique look', () => {
    const doc = compose('3-STRICT', { 'Visions of Paradise': 0.2 }).doc
    const unique = copy(['Item Class: Tablet', 'Rarity: Unique', 'Visions of Paradise', 'Irradiated Tablet', '--------', 'Item Level: 80'])
    expect(arg(doc, unique, 'PlayAlertSound')?.[0]).not.toBe('5')
  })

  it('Tink stays Tink, and other sections are unchanged (PoE 1 and PoE 2 looks)', () => {
    const c = defaultCurrency()
    // Only the outline says the mechanic there.
    expect(currencyLook(5, 'tablets2', c, 'Breach Tablet')).toEqual({ ...currencyLook(5, 'tablets2', c), border: [...TABLET_LOOK.Breach.rgb, 255] })
    for (const game of ['poe1', 'poe2'] as const) {
      lootGame.value = game
      for (const cat of ['orbs', 'fragother', 'frag2', 'uniqtablet2']) {
        for (const s of [1, 2, 3, 4] as const) expect(currencyLook(s, cat, c, 'Breach Tablet'), `${game} ${cat} ${s}`).toEqual(currencyLook(s, cat, c))
      }
    }
    lootGame.value = 'poe2'
  })
})
