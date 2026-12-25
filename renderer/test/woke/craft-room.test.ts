// The room a base's implicit gives or takes ("-1 Prefix Modifier allowed" on a
// Gloam Ring), and a rune's room, which stays behind with the rune.
import { beforeAll, describe, expect, it, vi } from 'vitest'
import { createSSRApp, h, nextTick, reactive } from 'vue'
import { renderToString } from 'vue/server-renderer'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { limitsFor, slotsOf } from '@/web/woke/craft/engine'
import { socket, type SimItem, type Step } from '@/web/woke/craft/sim'
import { addStep, uncorrupted } from '@/web/woke/craft/edits'
import type { CraftBase } from '@/web/woke/craft/setup'
import type { Gen, ModPool } from '@/web/woke/craft/pool'

vi.mock('@/web/overlay/widget-registry', () => ({ registry: { widgets: [] } }))
vi.stubGlobal('document', { documentElement: { style: { setProperty () {} }, dataset: {}, setAttribute () {} }, addEventListener () {}, removeEventListener () {} })
vi.stubGlobal('window', { addEventListener () {}, removeEventListener () {}, innerWidth: 1920, innerHeight: 1080, matchMedia: () => ({ matches: false, addEventListener () {} }) })
const { default: CraftWindow } = await import('@/web/woke/craft/CraftWindow.vue')

interface Win {
  item: { value: SimItem }
  pool: { value: ModPool }
  steps: { value: Step[] }
  read: (p: { clipboard: string }) => Promise<void>
  bases: { value: CraftBase[] }
  setBase: (b: CraftBase) => void
}
const ring = (base: string, implicits: string[]) => `Item Class: Rings\nRarity: Rare\nDoom Loop\n${base}\n--------\nItem Level: 82\n--------\n{ Implicit Modifier }\n${implicits.join('\n')}\n--------\n`
async function open (text: string): Promise<Win> {
  let win: Win | null = null
  const comp = CraftWindow as unknown as { setup: (p: unknown, c: unknown) => Win }
  const config = reactive({ action: null, omens: [], lastBase: null, lastLevel: 82 })
  await renderToString(createSSRApp({ setup () { win = comp.setup({ config, press: null }, { emit () {}, expose () {}, attrs: {}, slots: {} }); return () => h('i') } }))
  await win!.read({ clipboard: text })
  await nextTick()
  await vi.waitFor(() => expect(win!.bases.value.length).toBeGreaterThan(0))
  return win!
}
/** The item with as many mods of a side as it takes. */
function filled (w: Win, side: Gen): SimItem {
  let i = w.item.value
  while (slotsOf(i).free[side]) {
    const taken = i.mods.flatMap(m => m.mod ? [m.mod.family] : [])
    i = addStep(i, w.pool.value.mods.find(m => m.gen === side && m.level <= 82 && !taken.includes(m.family))!, () => 0.5).item
  }
  return i
}

/** A base, its implicit, and the prefixes and suffixes a rare one takes. */
type Room = [base: string, lines: string[], room: [prefix: number, suffix: number]]
const BASES: Record<'poe1' | 'poe2', Room[]> = {
  poe1: [['Cogwork Ring', ['-1 Prefix Modifier allowed', '+1 Suffix Modifier allowed'], [2, 4]], ['Composite Ring', ['+3 Prefix Modifiers allowed', '-3 Suffix Modifiers allowed'], [6, 0]]],
  poe2: [['Gloam Ring', ['-1 Prefix Modifier allowed', '+1 Suffix Modifier allowed'], [2, 4]], ['Tenebrous Ring', ['-2 Prefix Modifiers allowed', '+2 Suffix Modifiers allowed'], [1, 5]]]
}
for (const game of ['poe1', 'poe2'] as const) {
  describe(`the room of an item, ${game}`, () => {
    beforeAll(async () => {
      Data.useGameData(game); await Data.init()
      if (game === 'poe2') useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    })

    it.each(BASES[game])('%s has what its implicit says', async (base, lines, [prefix, suffix]) => {
      const w = await open(ring(base, lines))
      expect(limitsFor(w.item.value)).toEqual({ prefix, suffix })
      // Uncorrupted, its implicits are its own again.
      expect(limitsFor(uncorrupted({ ...w.item.value, corrupted: true }, ['+20 to maximum Life']))).toEqual({ prefix: 3, suffix: 3 })
    })

    it('mods past a new base\'s room come off, and it says which', async () => {
      const [base, lines] = BASES[game][0]
      const w = await open(ring(base, lines))
      const full = filled(w, 'suffix')
      expect(full.mods).toHaveLength(4)
      const { baseStep } = await import('@/web/woke/craft/edits')
      const s = baseStep(full, { ...full, base: 'Sapphire Ring', baseRoom: undefined, mods: [] }, w.pool.value)
      expect(s.item.mods).toHaveLength(3)
      expect(s.note).toMatch(/^Sapphire Ring: it has no room for .+, so that came off \(Undo brings it back\)$/)
      // Picked in the window, the new base's own room counts.
      w.setBase(w.bases.value.find(b => b.name === 'Sapphire Ring')!)
      expect(limitsFor(w.item.value)).toEqual({ prefix: 3, suffix: 3 })
    })
  })
}
describe('a rune\'s room', () => {
  it('stays behind with the rune on another kind of gear', async () => {
    const w = await open(ring('Gloam Ring', ['-1 Prefix Modifier allowed', '+1 Suffix Modifier allowed']))
    const armour = { ...w.item.value, itemClass: 'Body Armours', baseRoom: undefined, sockets: 1 }
    const with1 = socket(armour, { name: 'A rune', effect: { extra: { suffix: 1 } } })
    expect(limitsFor(with1)).toEqual({ prefix: 3, suffix: 4 })
    const { baseStep } = await import('@/web/woke/craft/edits')
    const s = baseStep(with1, { ...w.item.value, base: 'Sapphire Ring', baseRoom: undefined }, w.pool.value)
    expect(s.item.runes).toEqual([])
    expect(limitsFor(s.item)).toEqual({ prefix: 3, suffix: 3 })
  })
})
