// What the Craft window does with a real copy of each game, pinned before its
// logic moved out into small files: history, the rail, omens, corruption lists,
// what a held currency lights, the pips and the keys.
import { beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture } from '../helpers/game-data'
import { mountSetup, settle, stubPage } from '../helpers/mount-setup'

/* eslint-disable @typescript-eslint/no-explicit-any -- a stand-in page and the window's own setup state */
vi.mock('@/web/overlay/widget-registry', () => ({ registry: { widgets: [] } }))
stubPage()
const listeners: Record<string, Array<(e: any) => void>> = {}
Object.assign(window, { addEventListener: (t: string, f: any) => { (listeners[t] ??= []).push(f) }, removeEventListener: (t: string, f: any) => { listeners[t] = (listeners[t] ?? []).filter(x => x !== f) } })
class El { type = ''; isContentEditable = false; constructor (readonly win: 'craft' | 'other' | null = null) {} closest () { return this.win && { querySelector: () => this.win === 'craft' ? {} : null } } }
class Input extends El {}
for (const [k, c] of Object.entries({ HTMLElement: El, HTMLInputElement: Input, HTMLTextAreaElement: class extends El {}, HTMLSelectElement: class extends El {} })) vi.stubGlobal(k, c)
vi.stubGlobal('getComputedStyle', () => ({ getPropertyValue: () => '1' }))
const { default: CraftWindow } = await import('@/web/woke/craft/CraftWindow.vue')

async function open (name: string, action: string | null = null) {
  for (const k of Object.keys(listeners)) listeners[k] = []
  const config = { action, omens: [] as string[], lastBase: null, lastLevel: null } as any
  const { reactive } = await import('vue')
  const live = reactive(config)
  const { state } = mountSetup(CraftWindow, { config: live, press: { clipboard: fixture(name) } })
  await vi.waitFor(() => { expect(state.steps).toHaveLength(1); expect(state.bases.length).toBeGreaterThan(0) }, { timeout: 15_000 })
  await settle()
  return { w: state, config: live }
}
const key = (k: string, target: unknown, more = {}) => {
  const e = { key: k, code: '', target, ctrlKey: false, altKey: false, metaKey: false, shiftKey: false, repeat: false, defaultPrevented: false, preventDefault () { this.defaultPrevented = true }, ...more }
  for (const f of listeners.keydown) f(e)
  return e
}

for (const [game, rare, unique, ops] of [
  ['poe1', 'items/rare-body-armour-tiers.txt', 'items/unique-bubonic-trail.txt', { rail: ['chaos', 'exalt', 'annul', 'scour', 'divine', 'vaal'], chaos: ['m|prefix|can', 'm|suffix|can'], vaal: ['none', 'implicit', 'sockets', 'brick'], unique: ['vaal'] }],
  ['poe2', 'poe2/RareItem.txt', 'poe2/UniqueItem.txt', { rail: ['exalt', 'chaos', 'annul', 'divine', 'fracture', 'vaal'], chaos: ['m|prefix|can', 'm|suffix|can', 'm|prefix|on', 'm|suffix|on'], vaal: ['none', 'enchant', 'reroll', 'socket'], unique: ['vaal'] }]
] as const) {
  describe(`the Craft window, ${game}`, () => {
    beforeAll(async () => {
      Data.useGameData(game); await Data.init('en')
      if (game === 'poe2') useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    })

    it('item levels in a row are one step, and back to the first level is none', async () => {
      const { w } = await open(rare)
      const was = w.item.itemLevel
      w.setLevel(was - 3); w.setLevel(was - 7)
      expect(w.steps).toHaveLength(2)
      expect(w.steps[1].note).toMatch(new RegExp(`^Item level ${was} → ${was - 7}: \\d+ tiers? out of reach$`))
      w.setLevel(was)
      expect(w.steps).toHaveLength(1)
      expect(w.pos).toBe(0)
      // After an undo it's a new step, and what was undone is gone.
      w.setLevel(was - 3); w.setRarity('magic'); w.go(1); w.setLevel(was - 5)
      expect(w.steps.map((s: any) => s.label)).toEqual(['Your item', `ilvl ${was - 3}`, `ilvl ${was - 5}`])
    })

    it('qualities in a row are one step, from the first', async () => {
      const { w } = await open(rare)
      const was = w.item.quality
      w.setQuality(3); w.setQuality(7)
      expect(w.steps.map((s: any) => s.note).slice(1)).toEqual([`Quality ${was}% → 7%`])
    })

    it('undo over a base change brings its lists back', async () => {
      const { w } = await open(rare)
      const pool = w.pool
      w.setBase(w.bases.find((b: any) => b.category === 'Amulet'))
      await settle()
      expect(w.pool).not.toBe(pool)
      w.go(0)
      await settle()
      expect(w.pool).toBe(pool)
    })

    it('the rail holds what the item takes, and a held orb narrows the lists', async () => {
      const { w, config } = await open(rare)
      const ids = w.railActions.map((a: any) => a.id)
      expect(ids).toEqual(expect.arrayContaining([...ops.rail]))
      expect(ids).not.toContain('architect')
      w.pickUp('chaos')
      expect(w.held).toBe(true)
      expect([...w.focusKeys].sort()).toEqual([...ops.chaos].sort())
      w.pickUp('chaos')
      expect(config.action).toBe(null)
      expect(w.held).toBe(false)
    })

    it('a Vaal Orb lists what it can do, on a rare and on a unique', async () => {
      const { w } = await open(rare)
      await vi.waitFor(() => { w.pickUp('vaal'); if (!w.held) w.pickUp('vaal'); expect(w.corruptList.map((o: any) => o.id)).toEqual([...ops.vaal]) }, { timeout: 15_000 })
      expect(w.lit).toEqual(['imp'])
      const u = (await open(unique)).w
      expect(u.corruptBlocks.map((b: any) => b.id)).toEqual([...ops.unique])
      expect(u.stacked).toBe(true)
    })

    it('a row that can\'t roll says why, and the item\'s own mod comes off', async () => {
      const { w } = await open(rare)
      const rows = [...w.listOf('prefix'), ...w.listOf('suffix')]
      const on = rows.filter((r: any) => r.state === 'on')
      expect(on.length).toBeGreaterThan(0)
      expect(on.map(w.lockOf)).toEqual(on.map(() => null))
      const group = rows.find((r: any) => r.lock === 'group')
      if (group) expect([w.markOf(group), w.lockOf(group)]).toEqual(['group', expect.stringContaining('Shares a group with: ')])
      const n = w.item.mods.length
      w.removeRowMod(on[0], { stopPropagation () {} })
      expect(w.item.mods).toHaveLength(n - 1)
      expect(w.steps[1].label).toBe('Remove')
    })

    it('1 to 9, Space and Ctrl+Z are Craft\'s only when the press is meant for it', async () => {
      const { w, config } = await open(rare)
      const first = w.railActions[0].id
      // Another window, or typing: not Craft's.
      expect(key('1', new El('other')).defaultPrevented).toBe(false)
      expect(key('1', new Input('craft')).defaultPrevented).toBe(false)
      expect(config.action).toBe(null)
      expect(key('1', new El('craft')).defaultPrevented).toBe(true)
      expect(config.action).toBe(first)
      // Right after the Craft key, a press on the plain page is Craft's too.
      key('1', window)
      expect(config.action).toBe(null)
      // A click on another window takes the keys away.
      for (const f of listeners.pointerdown) f({ target: new El('other') })
      expect(key('1', window).defaultPrevented).toBe(false)
      expect(config.action).toBe(null)
      // Space uses the held orb; Ctrl+Z takes it back from anywhere but a search box.
      w.pickUp('annul')
      key(' ', new El('craft'))
      expect(w.pos).toBe(1)
      key('z', new Input('other'), { ctrlKey: true })
      expect(w.pos).toBe(1)
      key('z', new El('other'), { ctrlKey: true })
      expect(w.pos).toBe(0)
      key('Z', new El('other'), { ctrlKey: true, shiftKey: true })
      expect(w.pos).toBe(1)
      key('Escape', new El('other'))
      expect(w.held).toBe(false)
    })
  })
}

describe('PoE 2 only', () => {
  it('omens that pull the same way don\'t stack', async () => {
    const { w, config } = await open('poe2/RareItem.txt')
    w.pickUp('exalt')
    const [left, right] = ['Omen of Sinistral Exaltation', 'Omen of Dextral Exaltation']
    w.toggleOmen(left); w.toggleOmen('Omen of Greater Exaltation')
    expect(config.omens).toEqual([left, 'Omen of Greater Exaltation'])
    w.toggleOmen(right)
    expect(config.omens).toEqual(['Omen of Greater Exaltation', right])
    w.toggleOmen(right)
    expect(config.omens).toEqual(['Omen of Greater Exaltation'])
  })

  it('a corrupted helmet takes the Architect\'s Orb, and a new item lets it go', async () => {
    const { w } = await open('poe2/CorruptedHelmetVaalAdvanced.txt')
    expect(w.railActions.map((a: any) => a.id)).toContain('architect')
    const { config } = await open('poe2/RareItem.txt', 'architect')
    expect(config.action).toBe(null)
  })
})
