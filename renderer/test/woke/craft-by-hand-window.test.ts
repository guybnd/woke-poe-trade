/* eslint-disable @typescript-eslint/no-explicit-any -- a component's own setup state */
// The Craft window's own part of changing an item by hand (Guy, 24 Dec): the
// base a unique goes back to, and a copied corrupted item's own implicits.
import { vi, describe, it, expect, beforeAll, afterAll } from 'vitest'
import { reactive } from 'vue'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture } from '../helpers/game-data'
import { mountSetup, settle, stubPage } from '../helpers/mount-setup'
vi.mock('@/web/overlay/widget-registry', () => ({ registry: { widgets: [] } }))

type Win = Record<string, any>
let CraftWindow: any
async function open (text: string): Promise<Win> {
  const config = reactive({ action: null, omens: [], lastBase: null, lastLevel: 82 })
  const { state } = mountSetup(CraftWindow, { config, press: { clipboard: text } })
  await vi.waitFor(() => expect((state as Win).bases.length).toBeGreaterThan(0), 20_000)
  await settle(10)
  return state as Win
}
async function use (game: 'poe1' | 'poe2') {
  Data.useGameData(game); await Data.init('en')
  if (game === 'poe2') useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
  stubPage()
  vi.stubGlobal('getComputedStyle', () => ({ getPropertyValue: () => '1' }))
  CraftWindow = (await import('@/web/woke/craft/CraftWindow.vue')).default
}
afterAll(() => { vi.unstubAllGlobals() })

describe('poe1', () => {
  beforeAll(() => use('poe1'), 60_000)

  it('a corrupted belt gets its base\'s implicit back, also after a trip to another base', async () => {
    const text = fixture('items/rare-belt-catalysed.txt')
    const base = /^Rarity: Rare\r?\n.+\r?\n(.+)$/m.exec(text)![1].trim()
    const w = await open(text.replace(/\{ Implicit Modifier/, '{ Corruption Implicit Modifier').trimEnd() + '\n--------\nCorrupted\n')
    expect(w.item.corrupted).toBe(true)
    const vaaled = w.implicits
    expect(vaaled.length).toBeGreaterThan(0)
    w.uncorrupt()
    await settle(5)
    const own = w.implicits
    expect(own.length).toBeGreaterThan(0)
    const other = w.bases.find((b: any) => b.itemClass === 'Belts' && b.name !== base)
    w.setBase(other)
    await settle(5)
    expect(w.item.base).toBe(other.name)
    w.setBase(w.bases.find((b: any) => b.name === base))
    await settle(5)
    expect(w.implicits).toEqual(own)
  })
})

describe('poe2', () => {
  beforeAll(() => use('poe2'), 60_000)

  it('a unique on a Runemastered base goes to the plain base, and Undo brings it back', async () => {
    const text = fixture('poe2/UniqueItem.txt')
    const base = /^Rarity: Unique\r?\n.+\r?\n(.+)$/m.exec(text)![1].trim()
    const w = await open(text.replace(base, `Runemastered ${base}`))
    expect(w.cleanItem?.base).toBe(base)
    w.setRarity('magic')
    await settle(5)
    expect([w.item.rarity, w.item.base, w.item.mods.length]).toEqual(['magic', base, 0])
    expect(w.rowsOf.prefix.length).toBeGreaterThan(3)
    w.go(0)
    await settle(5)
    expect(w.item.rarity).toBe('unique')
  })
})
