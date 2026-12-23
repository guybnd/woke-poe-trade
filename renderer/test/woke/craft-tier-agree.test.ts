// One tier per mod (Guy, 24 Dec): the item card reads the item's tier, the lists
// the data's, and on an item from an older patch they said T3 and T2 for one mod.
// Real items from each game with the real mod data.
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, itemLineWording, template, type CraftGame, type CraftModFile } from '@/web/woke/craft/pool'
import { matchMods, poe1KindOf, readCraftItem, type CraftItem, type KindOf } from '@/web/woke/craft/item'
import { actionsFor, omensFor } from '@/web/woke/craft/actions'
import { outcomeOf } from '@/web/woke/craft/engine'
import { modRows } from '@/web/woke/craft/rows'
import { focusOf, litBy, ownList } from '@/web/woke/craft/focus'

const file = (f: string) => JSON.parse(readFileSync(join(__dirname, '../../public/data', f), 'utf8')) as CraftModFile
const files = { poe1: file('craft-mods.json'), poe2: file('poe2/mod-tiers.json') }
let poe2KindOf: KindOf
async function poe2 () {
  Data.useGameData('poe2'); await Data.init('en')
  useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
  poe2KindOf = (await import('@/web/woke/craft/poe2/kind')).poe2KindOf
}
function load (game: CraftGame, rel: string): { item: CraftItem, pool: ModPool } {
  const text = fixture(rel)
  const raw = readCraftItem(game, text, parseItem(text), files[game], game === 'poe2' ? poe2KindOf : poe1KindOf)
  const pool = new ModPool(game, raw.kind ?? '', files[game])
  return { item: matchMods(raw, pool), pool }
}
// The numbers rolled, and a data text's ranges.
const values = (l: string) => (l.replace(/\(-?[\d.]+--?[\d.]+\)/g, '').match(/-?\d+(?:\.\d+)?/g) ?? []).map(Number)
const holds = (text: string, line: string) => {
  const r = [...text.matchAll(/\((-?[\d.]+)-(-?[\d.]+)\)|(-?\d+(?:\.\d+)?)/g)].map(m => m[3] ? [Number(m[3]), Number(m[3])] : [Number(m[1]), Number(m[2])].sort((a, b) => a - b))
  const v = values(line)
  return r.length === v.length && r.every(([a, b], i) => v[i] >= a && v[i] <= b)
}

const ITEMS: Record<CraftGame, string[]> = {
  poe1: ['rare-sword-ele-chaos', 'rare-body-armour-tiers', 'rare-body-armour-es', 'rare-body-armour-ar-ev-es', 'rare-body-fractured-fire-res', 'rare-ring', 'rare-belt-catalysed', 'magic-ring'].map(n => `items/${n}.txt`),
  poe2: ['FracturedFireResBody', 'RareRingResLife', 'RareFlail', 'RareSpear', 'RareAmuletInstilled', 'RareBuckler', 'RareTalisman', 'HunterPrefixBow'].map(n => `poe2/${n}.txt`)
}

for (const game of ['poe1', 'poe2'] as const) {
  describe(`${game}: the card and the lists name one tier`, () => {
    beforeAll(async () => {
      if (game === 'poe2') await poe2()
      else await Data.init('en')
    })

    it.each(ITEMS[game])('%s', (rel) => {
      const { item, pool } = load(game, rel)
      const matched = item.mods.filter(m => m.mod && pool.mods.includes(m.mod))
      expect(matched.length).toBeGreaterThan(0)
      for (const m of matched) {
        const say = `${m.lines.join(' / ')} is ${m.mod!.text}`
        expect(m.tier, say).toBe(m.mod!.tier)
        // It is the same stat, and the tier that holds the roll when one does.
        const line = m.mod!.text
        if (line.includes('\n') || m.lines.length > 1) continue
        expect(itemLineWording(m.lines[0]), say).toBe(template(line))
        const could = pool.mods.some(x => x.family === m.mod!.family && x.gen === m.gen && template(x.text) === template(line) && holds(x.text, m.lines[0]))
        if (could) expect(holds(line, m.lines[0]), say).toBe(true)
      }
    })
  })
}

describe('poe1: a current copy keeps the tier the game gives it', () => {
  it('a name whose range is the data\'s own', async () => {
    Data.useGameData('poe1'); await Data.init('en')
    const { pool } = load('poe1', 'items/rare-body-armour-tiers.txt')
    for (const m of pool.mods.filter(x => !x.text.includes('\n') && x.name)) {
      // As the game prints it, its roll past the range too (an item older than the mod's last change).
      const lines = [m.text.replace(/\((-?[\d.]+)-(-?[\d.]+)\)/g, (r, _a, b: string) => `${Number(b) + 500}${r}`)]
      expect(pool.find(m.name, m.gen, m.tier, lines)?.text, m.text).toBe(m.text)
    }
  })
})

describe('an older copy\'s mod goes to the tier holding its roll', () => {
  it.each([
    ['poe1', 'One_Hand_Swords', 'prefix', 'Humming', 10, 'Adds 4(4-5) to 80(80-94) Lightning Damage'],
    ['poe2', 'Bows', 'prefix', 'Humming', 10, 'Adds 1(1-2) to 20(20-30) Lightning Damage'],
    // No range to go by: the tier number differs from the data's.
    ['poe2', 'Boots_str', 'prefix', 'Runner\'s', 5, '15% increased Movement Speed']
  ] as const)('%s %s', (game, kind, gen, name, tier, line) => {
    const found = new ModPool(game, kind, files[game]).find(name, gen, tier, [line])!
    expect(template(found.text)).toBe(itemLineWording(line))
    expect(holds(found.text, line), found.text).toBe(true)
  })

  it('a name that is another stat\'s now matches nothing; a reworded stat keeps its mod', () => {
    const find = (kind: string, name: string, gen: 'prefix' | 'suffix', tier: number, line: string) => new ModPool('poe2', kind, files.poe2).find(name, gen, tier, [line])
    expect(find('Wands', 'Malignant', 'prefix', 4, '71(65-74)% increased Chaos Damage')).toBeUndefined()
    expect(find('Staves', 'Glyphic', 'prefix', 1, '171(189-208)% increased Spell Damage')).toBeUndefined()
    expect(find('Bows', 'of Ruin', 'suffix', 2, '+4.4(3.81-4.4)% to Critical Hit Chance')?.text).toMatch(/increased Critical Hit Chance/)
  })
})

describe('poe2: what a bone, a Bloodvial and a Forgemark list', () => {
  beforeAll(poe2)
  const act = (id: string) => actionsFor('poe2').find(a => a.id === id)!
  const omen = (lord: string) => omensFor('poe2').filter(o => o.lord === lord)

  it('only a Bloodvial, and a bone with a lord\'s omen, list just their own', () => {
    expect(ownList(act('bone:ancient-collarbone'), [])).toBe(false)
    expect(ownList(act('bone:ancient-collarbone'), omensFor('poe2').filter(o => o.side === 'prefix'))).toBe(false)
    for (const lord of ['Ulaman', 'Amanamu', 'Kurgal']) expect(ownList(act('bone:ancient-collarbone'), omen(lord))).toBe(true)
    expect(ownList(act('blood-rithva'), [])).toBe(true)
    expect(ownList(act('forge-gold'), [])).toBe(false)
  })

  it('a mod under an Ancient bone\'s level fades on a full side too', () => {
    const { item, pool } = load('poe2', 'poe2/RareRingResLife.txt')
    const o = outcomeOf(item, pool, act('bone:ancient-collarbone'), omensFor('poe2').filter(o => o.side === 'suffix'))
    const row = modRows(item, pool, 'suffix', o, act('bone:ancient-collarbone')).find(r => /to all Attributes/.test(r.text))!
    expect(row.lock).toBe('grade')
  })

  it('a plain bone can also give the item\'s own mods, on the side it lands on; a refused currency fades nothing', () => {
    const { item, pool } = load('poe2', 'poe2/RareRingResLife.txt')
    const bone = act('bone:ancient-collarbone')
    const o = outcomeOf(item, pool, bone)
    const keys = focusOf(o, litBy(bone, null, o), s => o.adds[s].length > 0)!
    expect(keys.sort()).toEqual(['b|prefix', 'm|prefix|can', 'm|prefix|full'])
    const own = outcomeOf(item, pool, bone, omen('Kurgal'))
    expect(focusOf(own, litBy(bone, null, own), s => own.adds[s].length > 0)).toEqual(['b|prefix'])
    const forge = act('forge-gold')
    const no = outcomeOf({ ...item, mods: item.mods.map((m, i) => i ? m : { ...m, fractured: true }) }, pool, forge)
    expect(no.ok).toBe(false)
    expect(focusOf(no, litBy(forge, null, no), () => false)).toBe(null)
  })
})
