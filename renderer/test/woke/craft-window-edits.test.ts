// The Craft window's own edits (right-click a mod, drag a roll) and the card's
// labels, on real copies of both games.
import { beforeAll, describe, expect, it, vi } from 'vitest'
import { createSSRApp, h, nextTick, reactive, type Component } from 'vue'
import { renderToString } from 'vue/server-renderer'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture } from '../helpers/game-data'
import { weaponBaseOf, weaponWith } from '@/web/woke/craft/weapon'
import { outcomeOf } from '@/web/woke/craft/engine'
import { POE2_ACTIONS } from '@/web/woke/craft/actions'
import type { ItemMod } from '@/web/woke/craft/item'
import type { SimItem, Step } from '@/web/woke/craft/sim'
import type { CraftBase } from '@/web/woke/craft/setup'
import type { ModPool } from '@/web/woke/craft/pool'

// Not the whole app: only Craft's own window.
vi.mock('@/web/overlay/widget-registry', () => ({ registry: { widgets: [] } }))
// The theme files set page styles as they load; there is no page here.
vi.stubGlobal('document', { documentElement: { style: { setProperty () {} }, dataset: {}, setAttribute () {} }, addEventListener () {}, removeEventListener () {} })
vi.stubGlobal('getComputedStyle', () => ({ getPropertyValue: () => '1', fontSize: '16px', zoom: '1' }))
vi.stubGlobal('window', { addEventListener () {}, removeEventListener () {}, innerWidth: 1920, innerHeight: 1080, matchMedia: () => ({ matches: false, addEventListener () {} }) })
const { default: CraftWindow } = await import('@/web/woke/craft/CraftWindow.vue')
const { default: CraftItemCard } = await import('@/web/woke/craft/CraftItemCard.vue')

interface Win {
  item: { value: SimItem }
  pool: { value: ModPool }
  steps: { value: Step[] }
  pos: { value: number }
  menu: { value: unknown }
  read: (p: { clipboard: string }) => Promise<void>
  openMenu: (m: ItemMod, e: MouseEvent) => void
  editMod: (how: 'remove' | 'fracture' | 'reroll' | 'max') => void
  setRoll: (m: ItemMod, line: number, k: number, value: number) => void
  toWhite: () => void
  go: (n: number) => void
  bases: { value: CraftBase[] }
  setBase: (b: CraftBase) => void
  corruptList: { value: Array<{ id: string, list?: string[] }> }
}

/** The window's own script, run without a page: its state and its handlers. */
async function open (name: string): Promise<Win> {
  let win: Win | null = null
  const comp = CraftWindow as unknown as { setup: (p: unknown, c: unknown) => Win }
  const config = reactive({ action: null, omens: [], lastBase: null, lastLevel: 82 })
  await renderToString(createSSRApp({
    setup () {
      win = comp.setup({ config, press: null }, { emit () {}, expose () {}, attrs: {}, slots: {} })
      return () => h('i')
    }
  }))
  await win!.read({ clipboard: fixture(name) })
  await nextTick()
  expect(win!.steps.value).toHaveLength(1)
  return win!
}
const edit = (w: Win, m: ItemMod, how: 'remove' | 'fracture') => { w.menu.value = { x: 0, y: 0, mod: m, tiers: [] }; w.editMod(how) }
const fracturing = POE2_ACTIONS.find(a => a.id === 'fracture')!

for (const [game, rare, unique] of [
  ['poe1', 'items/rare-body-armour-tiers.txt', 'items/unique-bubonic-trail.txt'],
  ['poe2', 'poe2/RareItem.txt', 'poe2/UniqueItem.txt']
] as const) {
  describe(`the Craft window's edits, ${game}`, () => {
    beforeAll(async () => {
      Data.useGameData(game); await Data.init()
      if (game === 'poe2') useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    })

    it('a mod fractured then unfractured by hand leaves the item not fractured', async () => {
      const w = await open(rare)
      expect(w.item.value.fractured).toBe(false)
      edit(w, w.item.value.mods[0], 'fracture')
      expect(w.item.value.fractured).toBe(true)
      edit(w, w.item.value.mods[0], 'fracture')
      expect(w.item.value.mods.some(m => m.fractured)).toBe(false)
      expect(w.item.value.fractured).toBe(false)
      if (game === 'poe2') expect(outcomeOf(w.item.value, w.pool.value, fracturing).why).toBeUndefined()
    })

    it('taking the fractured mod off by hand leaves the item not fractured', async () => {
      const w = await open(rare)
      edit(w, w.item.value.mods[0], 'fracture')
      edit(w, w.item.value.mods[0], 'remove')
      expect(w.item.value.fractured).toBe(false)
    })

    it('a fractured mod the lists don\'t know has the menu too, and white takes it off', async () => {
      const w = await open(rare)
      const at = w.item.value.mods.length - 1
      const line = '18(15-20)% increased bonuses gained from right Equipped Ring'
      const mods = w.item.value.mods.map((m, i) => i === at ? { ...m, mod: null as unknown as ItemMod['mod'], fractured: true, lines: [line] } : m)
      w.steps.value = [{ ...w.steps.value[0], item: { ...w.item.value, fractured: true, mods } }]
      await nextTick()
      const menu = () => w.openMenu(w.item.value.mods[at], { preventDefault () {}, clientX: 0, clientY: 0 } as unknown as MouseEvent)
      menu()
      expect(w.menu.value).toMatchObject({ tiers: [], locks: true, turns: true, title: '18% increased bonuses gained from right Equipped Ring' })
      w.editMod('max')
      expect(w.item.value.mods[at].lines[0]).toMatch(/^20/)
      menu(); w.editMod('fracture')
      expect([w.item.value.fractured, w.item.value.mods[at].fractured, w.item.value.mods.length]).toEqual([false, false, at + 1])
      w.go(0)
      menu(); w.editMod('remove')
      expect([w.item.value.fractured, w.item.value.mods.length]).toEqual([false, at])
      w.go(0)
      w.toWhite()
      expect(w.item.value).toMatchObject({ rarity: 'normal', mods: [], fractured: false })
      w.go(0)
      expect(w.item.value.mods).toHaveLength(at + 1)
      // One not revealed yet can only come off.
      w.steps.value = [{ ...w.steps.value[0], item: { ...w.item.value, mods: mods.map((m, i) => i === at ? { ...m, fractured: false, desecrated: true, unrevealed: true, lines: [] } as ItemMod : m) } }]
      await nextTick()
      menu()
      expect(w.menu.value).toMatchObject({ tiers: [], locks: false, turns: false, title: `Unrevealed Desecrated ${w.item.value.mods[at].gen === 'prefix' ? 'Prefix' : 'Suffix'}` })
      const gen = w.item.value.mods[at].gen
      w.editMod('remove')
      expect([w.item.value.mods.length, w.steps.value.at(-1)!.note]).toEqual([at, `Removed the unrevealed ${gen}`])
    })

    it('a base the fractured mod can\'t roll on leaves the item not fractured', async () => {
      const w = await open(rare)
      await vi.waitFor(() => expect(w.bases.value.length).toBeGreaterThan(0))
      edit(w, w.item.value.mods[0], 'fracture')
      const amulet = w.bases.value.find(b => b.category === 'Amulet')!
      w.setBase(amulet)
      expect(w.item.value.base).toBe(amulet.name)
      expect(w.item.value.fractured).toBe(w.item.value.mods.some(m => m.fractured))
      expect(w.item.value.fractured).toBe(false)
    })

    it('rolls set on two mods of a unique are two steps', async () => {
      const w = await open(unique)
      const rollable = w.item.value.mods.map((m, i) => ({ i, j: m.lines.findIndex(l => /\d\(-?\d+-\d+\)/.test(l)) })).filter(x => x.j === 0).slice(0, 2)
      expect(rollable).toHaveLength(2)
      const was = w.item.value.mods.map(m => m.lines[0])
      const top = (l: string) => { const r = /(\d+)\((-?\d+)-(\d+)\)/.exec(l)!; return Number(r[1]) === Number(r[3]) ? Number(r[2]) : Number(r[3]) }
      for (const { i } of rollable) w.setRoll(w.item.value.mods[i], 0, 0, top(was[i]))
      expect(w.steps.value).toHaveLength(3)
      // Undo takes only the second back.
      w.go(1)
      expect(w.item.value.mods[rollable[0].i].lines[0]).not.toBe(was[rollable[0].i])
      expect(w.item.value.mods[rollable[1].i].lines[0]).toBe(was[rollable[1].i])
    })

    it('rolls set twice on one mod stay one step', async () => {
      const w = await open(unique)
      const i = w.item.value.mods.findIndex(m => /\d\(-?\d+-\d+\)/.test(m.lines[0]))
      const [, lo, hi] = /\((-?\d+)-(\d+)\)/.exec(w.item.value.mods[i].lines[0])!
      const now = Number(/(\d+)\(/.exec(w.item.value.mods[i].lines[0])![1])
      for (const v of [lo, hi].map(Number).sort((a, b) => Number(a === now) - Number(b === now))) w.setRoll(w.item.value.mods[i], 0, 0, v)
      expect(w.steps.value).toHaveLength(2)
    })
  })
}

describe('a copy that says "Fractured Item" with no mod marked', () => {
  it('stays fractured whatever mod is taken off, PoE 2', async () => {
    Data.useGameData('poe2'); await Data.init()
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    const w = await open('poe2/FracturedItemNoModMarked.txt')
    expect(w.item.value.mods.some(m => m.fractured)).toBe(false)
    edit(w, w.item.value.mods[0], 'remove')
    expect(w.item.value.fractured).toBe(true)
  })
})

describe('a corrupted copy, PoE 2', () => {
  it("the Architect's Orb list leaves out the enchantment the item has", async () => {
    Data.useGameData('poe2'); await Data.init()
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    const w = await open('poe2/CorruptedHelmetVaalAdvanced.txt')
    expect(w.item.value.enchant).toBe('19(20-10)% reduced Attribute Requirements')
    const list = () => w.corruptList.value.find(o => o.id === 'arch-enchant')?.list ?? []
    await vi.waitFor(() => expect(list().length).toBeGreaterThan(5))
    expect(list().filter(e => /Attribute Requirements/.test(e))).toEqual([])
  })
})

describe('the card\'s weapon block', () => {
  // The words of each game's own copy: "Critical Strike Chance: 5.00%" (PoE 1), "Critical Hit Chance: 9.40%" (PoE 2).
  for (const [game, name, label] of [
    ['poe1', 'items/rare-sword-local-phys.txt', 'Critical Strike Chance'],
    ['poe2', 'poe2/RareItem.txt', 'Critical Hit Chance']
  ] as const) {
    it(`says ${label} in ${game}, as the copy does`, async () => {
      const text = fixture(name)
      expect(text).toContain(`${label}: `)
      const item = { game, name: 'x', base: 'x', itemClass: 'Bows', rarity: 'rare', itemLevel: 80, corrupted: false, mirrored: false, fractured: false, quality: 0, mods: [], kind: null, runes: [], runeLines: [], sockets: 0, enchant: null }
      const stats = weaponWith(weaponBaseOf(text, [])!, [])
      const html = await renderToString(createSSRApp({
        render: () => h(CraftItemCard as Component, { item, prev: null, fresh: false, tick: 0, stats, prevStats: null, implicits: [], runeText: () => [], previews: [], previewDps: null, free: { prefix: 3, suffix: 3 }, burst: '' })
      }))
      expect(/Critical (?:Hit|Strike) Chance/.exec(html)?.[0]).toBe(label)
    })
  }
})
