// The Craft window's logic, now in small files (history.ts, edits.ts,
// corrupting.ts, rail.ts, focus.ts, numbers.ts, read.ts), on real copies of both games.
import { readFileSync } from 'fs'
import { join } from 'path'
import { beforeAll, describe, expect, it } from 'vitest'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { actionsFor, POE2_OMENS } from '@/web/woke/craft/actions'
import { corrupts, heldCorrupting, outcomesOf, uniqueBlocks, worksOnCorrupted } from '@/web/woke/craft/corrupting'
import { baseStep, modStep, removeStep, rollStep, whiteStep } from '@/web/woke/craft/edits'
import { outcomeOf } from '@/web/woke/craft/engine'
import { focusOf, foldsOver, isLitBy, litBy } from '@/web/woke/craft/focus'
import { useSteps } from '@/web/woke/craft/history'
import { poe1KindOf } from '@/web/woke/craft/item'
import { bareNumbers, numbersOf, statLines, totalsOf } from '@/web/woke/craft/numbers'
import { poe2KindOf } from '@/web/woke/craft/poe2/kind'
import type { Rune } from '@/web/woke/craft/poe2/runes'
import type { CraftModFile } from '@/web/woke/craft/pool'
import { gradeMark, gradesFor, railFor, shortName, toggledOmens } from '@/web/woke/craft/rail'
import { readCopy } from '@/web/woke/craft/read'
import { clashesOf, lockMark, lockText } from '@/web/woke/craft/row-marks'
import { modRows, type ModRow } from '@/web/woke/craft/rows'
import { corruptShape, type SimItem, type Step } from '@/web/woke/craft/sim'
import type { SpecialData } from '@/web/woke/craft/special'

const J = (p: string) => JSON.parse(readFileSync(join(__dirname, '../../public/data', p), 'utf8'))
const special = J('poe2/corruption-special.json') as SpecialData

for (const [game, data, rare, weapon, unique] of [
  ['poe1', 'craft-mods.json', 'items/rare-body-armour-tiers.txt', 'items/rare-sword-local-phys.txt', 'items/unique-bubonic-trail.txt'],
  ['poe2', 'poe2/mod-tiers.json', 'poe2/RareItem.txt', 'poe2/RareItem.txt', 'poe2/UniqueItem.txt']
] as const) {
  describe(`Craft's parts, ${game}`, () => {
    const file = J(data) as CraftModFile
    const read = (name: string) => {
      const text = fixture(name)
      const got = readCopy(game, text, parseItem(text), file, game === 'poe2' ? poe2KindOf : poe1KindOf)
      if (!got.item) throw new Error(`no mod list for ${got.itemClass}`)
      return got
    }
    const x = (i: SimItem) => ({ game, enchants: game === 'poe2' ? ['10% increased Life'] : [], shape: corruptShape(i.itemClass, i.rarity, true, i.name, special), special })
    beforeAll(async () => {
      Data.useGameData(game); await Data.init()
      if (game === 'poe2') useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    })

    it('steps: an edit joins the last one only while nothing came between', () => {
      const { item } = read(rare)
      const step = (label: string): Step => ({ item: { ...item }, label, note: '', odds: '' })
      const h = useSteps()
      h.start(step('Your item'))
      expect(h.runFrom(() => true)).toBe(null)
      h.add(step('ilvl 5'))
      expect(h.runFrom(s => s.label === 'ilvl 5')).toBe(h.steps.value[0].item)
      expect(h.runFrom(s => s.label === 'Roll')).toBe(null)
      expect(h.prevItem.value).toBe(h.steps.value[0].item)
      h.add(step('Roll'))
      expect(h.to(1)).toBe(true)
      // Undone: a later step waits ahead, so the next edit is its own.
      expect(h.runFrom(s => s.label === 'ilvl 5')).toBe(null)
      expect(h.prevItem.value).toBe(null)
      expect(h.to(3)).toBe(false)
      h.add(step('Edit'))
      expect(h.steps.value.map(s => s.label)).toEqual(['Your item', 'ilvl 5', 'Edit'])
      h.dropLast()
      expect(h.steps.value.map(s => s.label)).toEqual(['Your item', 'ilvl 5'])
    })

    it('edits: remove, fracture, white and another base', () => {
      const { item, ctx } = read(rare)
      const m = item.mods[0]
      const gone = modStep(item, m, 'remove', Math.random)
      expect(gone.item.mods).toHaveLength(item.mods.length - 1)
      expect(gone.note).toMatch(/^Removed [^(]+$/)
      // The same word in the history as its row's remove; the other changes are edits.
      expect([gone.label, removeStep(item, m).label]).toEqual(['Remove', 'Remove'])
      expect(modStep(item, m, 'max', Math.random).label).toBe('Edit')
      const fractured = modStep(item, m, 'fracture', Math.random).item
      expect(fractured.fractured).toBe(true)
      const white = whiteStep({ ...fractured, quality: 0 }, true)
      expect(white.item).toMatchObject({ rarity: 'normal', name: item.base, quality: 20 })
      expect(white.item).toMatchObject({ mods: [], fractured: false })
      expect(white.note).toBe('Back to white, quality 20%')
      // Off from its row, it leaves no fractured item behind either.
      expect(removeStep(fractured, fractured.mods[0]).item.fractured).toBe(false)
      const same = baseStep(item, { ...item, base: 'Other Base', mods: [] }, ctx.pool)
      expect(same.note).toBe('Other Base: every mod fits, all kept')
      expect(same.item.runeLines).toBe(item.runeLines)
      const roll = item.mods.find(y => /\d\(\d+-\d+\)/.test(y.lines[0]))
      if (roll) {
        const set = rollStep(item, roll, 0, 0, -1e9, null) ?? rollStep(item, roll, 0, 0, 1e9, null)!
        expect(set).toMatchObject({ rollAt: item.mods.indexOf(roll), rollLine: 0 })
        expect(rollStep(item, roll, 0, 9, 1, null)).toBe(null)
      }
    })

    it('the rail: every orb takes this rarity, one per currency, its grades under it', () => {
      const { item } = read(rare)
      const all = actionsFor(game)
      const rail = railFor(item, all)
      expect(rail.every(a => a.takes.includes(item.rarity))).toBe(true)
      expect(rail.some(a => a.op !== 'corrupt' && corrupts(a.op))).toBe(false)
      const marks = Object.fromEntries(rail.map(a => [a.id, gradesFor(a, all).map(gradeMark).join('')]))
      expect(marks.exalt).toBe(game === 'poe2' ? 'IIIIII' : 'I')
      expect(shortName(rail.find(a => a.id === 'annul')!)).toBe('Annulment')
      const white = railFor({ ...item, rarity: 'normal', mods: [] }, all).map(a => a.id)
      expect(white).toContain('transmute')
      expect(white).not.toContain('exalt')
    })

    it('a held currency lights and narrows to what it touches', () => {
      const { item, ctx } = read(rare)
      const find = (id: string) => actionsFor(game).find(a => a.id === id)!
      const annul = outcomeOf(item, ctx.pool, find('annul'))
      expect(litBy(find('annul'), null, annul)).toEqual([])
      expect(focusOf(annul, [], () => false)!.sort()).toEqual([...new Set(item.mods.map(m => `m|${m.gen}|on`))].sort())
      expect(litBy(find('divine'), null, null)).toEqual(['m|prefix|on', 'm|suffix|on'])
      expect(litBy(find('vaal'), null, null)).toEqual(['imp'])
      expect(isLitBy(['m|prefix|on'], 'm|prefix')).toBe(true)
      expect(isLitBy(['m|prefix|on'], 'm|suffix')).toBe(false)
      expect(foldsOver('m|prefix|on')).toEqual(['m|prefix|on', 'm|prefix', 'side|prefix'])
      expect(foldsOver('x|suffix|blood')).toEqual(['x|suffix|blood', 'side|suffix'])
    })

    it('the item\'s own numbers match its copy, and a Divine\'s totals count them', () => {
      const { item, ctx } = read(weapon)
      const now = numbersOf(item, ctx, statLines(item, []))
      expect(now.weapon!.dps).toBeGreaterThan(bareNumbers(ctx).weapon!.dps)
      expect(now.defence).toBe(null)
      const [lo, hi] = /^Physical Damage: (\d+)-(\d+)/m.exec(fixture(weapon))!.slice(1).map(Number)
      const aps = Number(/^Attacks per Second: ([\d.]+)/m.exec(fixture(weapon))![1])
      const pdps = totalsOf(item, ctx, []).find(t => t.key === 'pdps')!.value
      expect(Math.abs(pdps / ((lo + hi) / 2 * aps) - 1)).toBeLessThan(0.02)
    })

    it('rows: a mod on the item excludes its group, and a full side says so', () => {
      const { item, ctx } = read(rare)
      const rows = modRows(item, ctx.pool, 'prefix', null, null)
      const clashes = clashesOf(rows)
      for (const [k, others] of Object.entries(clashes)) for (const o of others) expect(clashes[o]).toContain(k)
      const full = { ...rows[0], state: 'special', open: undefined, unknown: undefined } as ModRow
      expect(lockText(full, false)).toBe(null)
      expect(lockText(full, true)).toBe('Prefixes full: room opens if one is removed')
      expect(lockMark(full, true)).toBe('other')
      expect(lockMark({ ...full, state: 'blocked', lock: 'full', open: 0.1 }, false)).toBe('full')
    })

    it('a unique\'s Corruption section: the Vaal Orb, then what still works', () => {
      const { item } = read(unique)
      expect(uniqueBlocks({ ...item, corrupted: false }, x(item)).map(b => b.currency)).toEqual(['Vaal Orb'])
      const after = uniqueBlocks({ ...item, corrupted: true, enchant2: null }, x(item))
      expect(after.map(b => b.currency)).toEqual(game === 'poe2' ? ["Architect's Orb", 'Vaal Cultivation Orb'] : ['Vaal Orb'])
      expect(after[0].outcomes.length > 0).toBe(game === 'poe2')
      expect(uniqueBlocks({ ...item, corrupted: true, enchant2: 'x' }, x(item)).map(b => b.id)).toEqual([game === 'poe2' ? 'cultivate' : 'none'])
    })

    it('no enchantments in the data: the Vaal Orb\'s list leaves that outcome out', () => {
      const { item } = read(rare)
      const ids = (enchants: string[]) => outcomesOf('corrupt', item, { ...x(item), enchants }).map(o => o.id)
      expect(ids([])).not.toContain('enchant')
      expect(ids(['a']).includes('enchant')).toBe(game === 'poe2')
      const held = heldCorrupting('corrupt', { ...item, corrupted: false }, x(item))
      expect(held.each).toBeCloseTo(1 / held.outcomes.length)
      expect(held.badge).toBe('Vaal')
    })
  })
}

describe('PoE 2 only', () => {
  it('the currencies for a corrupted item', () => {
    expect(['corrupt', 'architect', 'cultivate', 'sacrifice'].filter(o => worksOnCorrupted(o as never))).toEqual(['architect', 'cultivate', 'sacrifice'])
  })
  it('one sure outcome is 100%, not the Architect\'s Orb\'s half and half', () => {
    const item = { name: 'x', itemClass: 'Rings', corrupted: true, enchant: 'a' } as SimItem
    const x = { game: 'poe2' as const, enchants: ['b'], shape: corruptShape('Rings', 'rare', false), special: null }
    expect(heldCorrupting('cultivate', item, x)).toMatchObject({ each: 1, badge: 'Cultivation', why: 'The only thing it can do.' })
    expect(heldCorrupting('sacrifice', item, x)).toMatchObject({ each: 1, badge: 'Sacrifice' })
    expect(heldCorrupting('architect', item, x)).toMatchObject({ each: 0.5, badge: 'Architect' })
  })
  it('omens that pull the same way take each other\'s place', () => {
    expect(toggledOmens(['Omen of Sinistral Exaltation'], 'Omen of Dextral Exaltation', POE2_OMENS)).toEqual(['Omen of Dextral Exaltation'])
    expect(toggledOmens(['Omen of Dextral Exaltation'], 'Omen of Dextral Exaltation', POE2_OMENS)).toEqual([])
  })
  it('a rune\'s transform and lines count, on the item or hovered', () => {
    const rune = { name: 'R', group: 'special', lines: ['Adds 1 to 2 Cold Damage'], effect: { transform: { Fire: 'Lightning' } } } as Rune
    const item = { mods: [{ gen: 'prefix', lines: ['Adds 5(4-6) to 9(8-10) Fire Damage'] }], runeLines: [], runes: [] as string[] } as unknown as SimItem
    expect(statLines(item, [rune])).toEqual(['Adds 5 to 9 Fire Damage'])
    const with1 = ['Adds 5 to 9 Lightning Damage', 'Adds 1 to 2 Cold Damage']
    expect(statLines({ ...item, runes: ['R'] }, [rune])).toEqual(with1)
    expect(statLines(item, [rune], { transform: rune.effect.transform, lines: rune.lines })).toEqual(with1)
  })
})
