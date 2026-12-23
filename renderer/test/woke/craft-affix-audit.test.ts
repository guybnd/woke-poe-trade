// Prefix/suffix audit of the Craft tool (21 Dec): room from runes and Liquid
// Emotions on a copy, PoE 2 flasks and charms never rare, a two-mod emotion's
// sides, what a Perfect essence can remove, a unique's mods off the slot count,
// essence-only rows that a Perfect essence can still add, the ranks an
// essence-only row names, and the Alchemy omens' split. Real rows from
// craft-mods.json (PoE 1) and poe2/mod-tiers.json + poe2/emotions.json (PoE 2).
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, type CraftMod, type CraftModFile, type EssenceMod, type Gen } from '@/web/woke/craft/pool'
import { readCraftItem, matchMods, poe1KindOf, type CraftItem, type ItemMod, type KindOf } from '@/web/woke/craft/item'
import { POE1_ACTIONS, POE2_ACTIONS, POE2_OMENS, type CraftAction } from '@/web/woke/craft/actions'
import * as Engine from '@/web/woke/craft/engine'
import { essenceOutcome, limitsFor, limitsOf, outcomeOf, slotsOf } from '@/web/woke/craft/engine'
import { pressEssence, rolledMod, simItemOf } from '@/web/woke/craft/sim'
import { rollRows } from '@/web/woke/craft/divine'
import * as Rows from '@/web/woke/craft/rows'
import { modRows } from '@/web/woke/craft/rows'
import type { EmotionFile } from '@/web/woke/craft/poe2/emotions'

const DATA = join(__dirname, '../../public/data')
const poe1File = JSON.parse(readFileSync(join(DATA, 'craft-mods.json'), 'utf8')) as CraftModFile
const poe2File = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8')) as CraftModFile
const emotions = JSON.parse(readFileSync(join(DATA, 'poe2/emotions.json'), 'utf8')) as EmotionFile
const act = (game: 'poe1' | 'poe2', id: string) => (game === 'poe2' ? POE2_ACTIONS : POE1_ACTIONS).find(a => a.id === id)!
const ESSENCE = (game: 'poe1' | 'poe2', e: EssenceMod): CraftAction => ({ id: 'essence', name: e.essence, game, group: 'other', takes: ['normal', 'magic', 'rare'], op: 'essence', text: '' })

function seeded (seed: number) {
  let s = (seed * 48271 + 11) % 2147483647 || 1
  return () => { s = (s * 16807) % 2147483647; return (s - 1) / 2147483646 }
}

/** A hand-built item of a kind, with mods from its pool. */
function made (game: 'poe1' | 'poe2', kind: string, rarity: CraftItem['rarity'], mods: ItemMod[] = [], itemClass = ''): CraftItem {
  return { game, name: 'Test', base: 'Test', itemClass, rarity, itemLevel: 84, corrupted: false, mirrored: false, fractured: false, quality: 0, mods, kind }
}
/** `n` mods of a side with no family shared (with each other or `avoid`). */
function pick (pool: ModPool, gen: Gen, n: number, avoid: string[] = [], itemLevel = 84): CraftMod[] {
  const taken = new Set(avoid.flatMap(f => f.split('+')))
  const out: CraftMod[] = []
  for (const m of pool.mods) {
    if (out.length >= n) break
    if (m.gen !== gen || m.level > itemLevel || m.family.split('+').some(f => taken.has(f))) continue
    if (pool.essences.some(e => e.text === m.text)) continue
    out.push(m)
    m.family.split('+').forEach(f => taken.add(f))
  }
  return out
}
const rolled = (ms: CraftMod[], extra: Partial<ItemMod> = {}) => ms.map(m => rolledMod(m, () => 0.5, extra))

let poe2KindOf: KindOf
let Emo: typeof import('@/web/woke/craft/poe2/emotions')
function load (game: 'poe1' | 'poe2', name: string) {
  const text = fixture(name)
  const file = game === 'poe2' ? poe2File : poe1File
  const parsed = parseItem(text)
  const raw = readCraftItem(game, text, parsed, file, game === 'poe2' ? poe2KindOf : poe1KindOf)
  const pool = new ModPool(game, raw.kind ?? '', file)
  return { raw, parsed, pool, text }
}

describe('PoE 2', () => {
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    poe2KindOf = (await import('@/web/woke/craft/poe2/kind')).poe2KindOf
    Emo = await import('@/web/woke/craft/poe2/emotions')
  })

  it('1: a copy with a socketed rune\'s "1 Suffix Modifier allowed" has room for a 4th suffix', () => {
    const { raw, pool } = load('poe2', 'poe2/RareBuckler.txt')
    const item = simItemOf(matchMods(raw, pool), 1, ['1 Suffix Modifier allowed'])
    expect(limitsFor(item)).toEqual({ prefix: 3, suffix: 4 })
    // Without the rune line, no extra room.
    expect(limitsFor(simItemOf(matchMods(raw, pool), 1, []))).toEqual({ prefix: 3, suffix: 3 })
  })

  it('1: a copied jewel with a crafted "+1 Suffix Modifier allowed" (Liquid Emotion) has room for a 3rd suffix', () => {
    const text = fixture('poe2/RareRubyJewel.txt').replace('{ Suffix Modifier "of Potency"', '{ Crafted Prefix Modifier }\n+1 Suffix Modifier allowed (crafted)\n{ Suffix Modifier "of Potency"')
    const parsed = parseItem(text)
    const raw = readCraftItem('poe2', text, parsed, poe2File, poe2KindOf)
    const pool = new ModPool('poe2', raw.kind ?? '', poe2File)
    const item = simItemOf(matchMods(raw, pool), 0, parsed.runeMods ?? [])
    expect(raw.mods.filter(m => m.gen === 'prefix').length).toBe(3)
    expect(limitsFor(item)).toEqual({ prefix: 2, suffix: 3 })
  })

  it('2: PoE 2 flasks and charms stay Normal, Magic or Unique: Regal, Alchemy and essences refuse', () => {
    for (const [kind, cls] of [['Life_Flasks', 'Life Flasks'], ['Mana_Flasks', 'Mana Flasks'], ['Charms', 'Charms']] as const) {
      const pool = new ModPool('poe2', kind, poe2File)
      expect(limitsOf('rare', kind)).toEqual({ prefix: 1, suffix: 1 })
      const magic = made('poe2', kind, 'magic', rolled([...pick(pool, 'prefix', 1), ...pick(pool, 'suffix', 1)]), cls)
      const regal = outcomeOf(magic, pool, act('poe2', 'regal'))
      expect(regal.ok).toBe(false)
      expect(regal.why).toMatch(/can't be Rare/)
      expect(outcomeOf(made('poe2', kind, 'normal', [], cls), pool, act('poe2', 'alch')).ok).toBe(false)
      // Transmutation and Augmentation still work on them.
      expect(outcomeOf(made('poe2', kind, 'normal', [], cls), pool, act('poe2', 'transmute')).ok).toBe(true)
      for (const e of pool.essences.slice(0, 3)) expect(essenceOutcome(magic, pool, e, ESSENCE('poe2', e)).ok).toBe(false)
    }
    // A ring still goes rare.
    const ring = new ModPool('poe2', 'Rings', poe2File)
    expect(outcomeOf(made('poe2', 'Rings', 'magic', rolled(pick(ring, 'prefix', 1))), ring, act('poe2', 'regal')).ok).toBe(true)
  })

  it('3: Potent Liquid Contempt adds one of two mods: each fits by its own side, the Suffixes row holds the suffix', () => {
    const { raw, pool } = load('poe2', 'poe2/RareRubyJewel.txt')
    const rows = Emo.emotionRows(emotions, raw.kind, pool)
    const row = rows.find(r => r.name === 'Potent Liquid Contempt')!
    expect(row.adds.map(a => a.gen)).toEqual(['prefix', 'suffix'])
    const asSuffix = Emo.emotionHold(row, 'suffix')!
    expect(asSuffix.gen).toBe('suffix')
    expect(asSuffix.text).toBe('+1 Prefix Modifier allowed')
    expect(asSuffix.emotion!.alts!.map(a => a.gen)).toEqual(['prefix'])
    // Both prefixes fractured: only a suffix can go, so only the suffix mod fits.
    const item = { ...matchMods(raw, pool), mods: matchMods(raw, pool).mods.map(m => m.gen === 'prefix' ? { ...m, fractured: true } : m) }
    const fits = Engine.emotionAdds(item, Emo.emotionHold(row)!)
    expect(fits.map(a => [a.gen, a.text])).toEqual([['suffix', '+1 Prefix Modifier allowed']])
    // Each side's row judged by that side's mod alone.
    expect(essenceOutcome(item, pool, Emo.emotionSide(row, 'prefix')!, ESSENCE('poe2', row.adds[0])).ok).toBe(false)
    expect(essenceOutcome(item, pool, Emo.emotionSide(row, 'suffix')!, ESSENCE('poe2', row.adds[0])).ok).toBe(true)
  })

  it('4: a Perfect essence on a full rare lists as removable only the mods whose removal makes room', () => {
    const kind = 'Body_Armours_str'
    const pool = new ModPool('poe2', kind, poe2File)
    const ess = pool.essences.find(e => e.essence === 'Perfect Essence of Ruin' && e.gen === 'prefix')!
    expect(ess).toBeTruthy()
    const mods = rolled([...pick(pool, 'prefix', 3, [ess.family]), ...pick(pool, 'suffix', 3, [ess.family])])
    const item = simItemOf(made('poe2', kind, 'rare', mods, 'Body Armours'), 0, [])
    const out = essenceOutcome(item, pool, ess, ESSENCE('poe2', ess))
    expect(out.ok).toBe(true)
    expect(out.removes.length).toBe(3)
    expect(out.removes.every(r => r.mod.gen === 'prefix')).toBe(true)
    expect(out.removes[0].chance).toBeCloseTo(1 / 3)
    const r = pressEssence(item, pool, ess, ESSENCE('poe2', ess), [], seeded(3))!
    expect(r.odds).toBe('Removed: 1 in 3')
  })

  it('5: a unique\'s own mods take no prefix slot and show no side on the Rolls tab', () => {
    const { raw, pool } = load('poe2', 'poe2/UniqueItem.txt')
    const item = simItemOf(matchMods(raw, pool), 0, [])
    expect(slotsOf(item).used).toEqual({ prefix: 0, suffix: 0 })
    const rr = rollRows(item)
    expect(rr.length).toBeGreaterThan(0)
    expect(rr.every(r => r.unique)).toBe(true)
  })

  it('6: an essence-only row on a full side still works when a Perfect essence gives it', () => {
    const kind = 'Body_Armours_str'
    const pool = new ModPool('poe2', kind, poe2File)
    const ess = pool.essences.find(e => e.essence === 'Perfect Essence of Ruin' && e.gen === 'prefix')!
    const mods = rolled([...pick(pool, 'prefix', 3, [ess.family]), ...pick(pool, 'suffix', 2, [ess.family])])
    const item = made('poe2', kind, 'rare', mods, 'Body Armours')
    const row = modRows(item, pool, 'prefix', null, null).find(r => r.state === 'special' && r.text === ess.text)!
    expect(row).toBeTruthy()
    expect(Rows.essenceRowOpen(item, pool, row.key)).toBe(true)
    // A row only lower ranks give (they take a Magic item) stays locked on a rare.
    const amulet = new ModPool('poe2', 'Amulets', poe2File)
    const am = made('poe2', 'Amulets', 'rare', rolled([...pick(amulet, 'prefix', 3), ...pick(amulet, 'suffix', 3)]), 'Amulets')
    const low = modRows(am, amulet, 'suffix', null, null).find(r => r.state === 'special' && /Lesser Essence of the Infinite/.test(r.why))!
    expect(low).toBeTruthy()
    expect(Rows.essenceRowOpen(am, amulet, low.key)).toBe(false)
  })

  it('7: an essence-only row names the rank that gives it when not every rank does', () => {
    const pool = new ModPool('poe2', 'Body_Armours_str', poe2File)
    const rows = modRows(made('poe2', 'Body_Armours_str', 'rare', [], 'Body Armours'), pool, 'prefix', null, null)
    const ruin = rows.find(r => r.state === 'special' && /Physical Damage from Hits taken as Chaos Damage/.test(r.text))!
    expect(ruin.why).toBe('Only from Perfect Essence of Ruin')
  })

  it('8: with Omen of Sinistral Alchemy the note gives the split: 3 prefixes and 1 suffix', () => {
    const pool = new ModPool('poe2', 'Rings', poe2File)
    const sin = POE2_OMENS.find(o => o.name === 'Omen of Sinistral Alchemy')!
    const dex = POE2_OMENS.find(o => o.name === 'Omen of Dextral Alchemy')!
    expect(outcomeOf(made('poe2', 'Rings', 'normal'), pool, act('poe2', 'alch'), [sin]).notes.join(' ')).toMatch(/3 prefixes and 1 suffix/)
    expect(outcomeOf(made('poe2', 'Rings', 'normal'), pool, act('poe2', 'alch'), [dex]).notes.join(' ')).toMatch(/1 prefix and 3 suffixes/)
  })
})

describe('PoE 1', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })

  it('1: a PoE 1 copy gets no extra room (no rune lines, no room lines)', () => {
    const pool = new ModPool('poe1', 'Rings', poe1File)
    const item = simItemOf(made('poe1', 'Rings', 'rare', rolled([...pick(pool, 'prefix', 3), ...pick(pool, 'suffix', 3)])), 0, [])
    expect(limitsFor(item)).toEqual({ prefix: 3, suffix: 3 })
  })

  it('2: PoE 1 has no flask mod list, and a PoE 1 ring still goes rare', () => {
    expect(Object.keys(poe1File.classes).some(k => /Flask|Charm/.test(k))).toBe(false)
    const pool = new ModPool('poe1', 'Rings', poe1File)
    expect(outcomeOf(made('poe1', 'Rings', 'magic', rolled(pick(pool, 'prefix', 1))), pool, act('poe1', 'regal')).ok).toBe(true)
    expect(limitsOf('rare', 'Rings')).toEqual({ prefix: 3, suffix: 3 })
  })

  it('4: a PoE 1 essence on a full rare still reforges it (no removal list)', () => {
    const pool = new ModPool('poe1', 'Rings', poe1File)
    const ess = pool.essences.find(e => e.essence.startsWith('Deafening'))!
    const item = made('poe1', 'Rings', 'rare', rolled([...pick(pool, 'prefix', 3), ...pick(pool, 'suffix', 3)]))
    const out = essenceOutcome(item, pool, ess, ESSENCE('poe1', ess))
    expect(out.ok).toBe(true)
    expect(out.removes).toEqual([])
  })

  it('5: a PoE 1 unique\'s mods take no prefix slot and show no side', () => {
    const { raw, pool } = load('poe1', 'items/unique-belt-catalysed.txt')
    const item = simItemOf(matchMods(raw, pool), 0, [])
    expect(item.mods.some(m => m.unique)).toBe(true)
    expect(slotsOf(item).used).toEqual({ prefix: 0, suffix: 0 })
    expect(rollRows(item).every(r => r.unique)).toBe(true)
  })

  it('6: a PoE 1 essence-only row on a full rare: the essence reforges, so it works', () => {
    const pool = new ModPool('poe1', 'Rings', poe1File)
    const item = made('poe1', 'Rings', 'rare', rolled([...pick(pool, 'prefix', 3), ...pick(pool, 'suffix', 3)]))
    const special = [...modRows(item, pool, 'prefix', null, null), ...modRows(item, pool, 'suffix', null, null)].filter(r => r.state === 'special')
    expect(special.length).toBeGreaterThan(0)
    for (const r of special) expect(Rows.essenceRowOpen(item, pool, r.key)).toBe(true)
  })

  it('7: PoE 1 essence-only rows keep the folded name (every rank gives them)', () => {
    let seen = 0
    for (const kind of Object.keys(poe1File.classes)) {
      const pool = new ModPool('poe1', kind, poe1File)
      for (const side of ['prefix', 'suffix'] as const) {
        for (const r of modRows(made('poe1', kind, 'rare'), pool, side, null, null).filter(x => x.state === 'special')) {
          seen++
          expect(r.why).not.toMatch(/\b(?:Whispering|Muttering|Weeping|Wailing|Screaming|Shrieking|Deafening) /)
        }
      }
    }
    expect(seen).toBeGreaterThan(0)
  })
})
