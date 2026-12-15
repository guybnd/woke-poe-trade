// Magic gear starts on its remembered base type or category (WOKEPOET-1006):
// per group, Always or Never, from the name's click and right-click menu.
import { beforeEach, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'

const widget: { wokeMagicBase?: { mode: 'never' | 'group' | 'always', groups: string[] } } = {}
vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: (type?: string) => type ? widget : ({ apiLatencySeconds: 2, accountName: '' }),
  saveConfigQuietly: () => {},
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { applyMagicBase, magicBasePrefs } from '@/web/woke/price-insight/magic-base'
import { setGroupOnBase, setMagicBaseMode } from '@/web/woke/price-insight/magic-base-menu'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

// What the price check opens on: 'base' (this base type) or 'category'.
function opens (text: string) {
  const { presets, active } = createPresets(parseItem(text), OPTS)
  applyMagicBase(parseItem(text), presets)
  const relaxed = presets.find(p => p.id === active)!.filters.searchRelaxed
  const base = presets.find(p => p.id === 'filters.preset_base_item')?.filters.searchRelaxed
  return {
    start: relaxed ? (relaxed.disabled ? 'base' : 'category') : 'none',
    group: relaxed?.magicGroup,
    // The exact Base item search always stays on the base.
    baseItem: base ? (base.disabled ? 'base' : 'category') : 'none'
  }
}

const FRACTURED_CIRCLET = `Item Class: Helmets
Rarity: Magic
Unassailable Lich's Circlet of Ephij
--------
Energy Shield: 248 (augmented)
--------
Requirements:
Level: 84
Int: 224
--------
Item Level: 85
--------
{ Fractured Prefix Modifier "Unassailable" (Tier: 1) — Defences, Energy Shield }
97(92-100)% increased Energy Shield
{ Suffix Modifier "of Ephij" (Tier: 1) — Elemental, Lightning, Resistance }
+48(46-48)% to Lightning Resistance
--------
Fractured Item`

beforeEach(() => { delete widget.wokeMagicBase })

describe('magic gear start (PoE 1)', () => {
  it('starts on the category until a choice is saved', async () => {
    Data.useGameData('poe1')
    await Data.init('en')
    expect(opens(fixture('items/magic-ring.txt'))).toMatchObject({ start: 'category', group: 'rings' })
    expect(widget.wokeMagicBase).toBeUndefined()
  })

  it('a ticked group starts on its base; other groups stay on the category', () => {
    setGroupOnBase('rings', true)
    expect(magicBasePrefs()).toEqual({ mode: 'group', groups: ['rings'] })
    expect(opens(fixture('items/magic-ring.txt')).start).toBe('base')
    setGroupOnBase('boots', true)
    setGroupOnBase('rings', false)
    expect(opens(fixture('items/magic-ring.txt')).start).toBe('category')
    // Nothing left ticked: the setting goes away.
    setGroupOnBase('boots', false)
    expect(widget.wokeMagicBase).toBeUndefined()
  })

  it('Always and Never set every group, and keep the ticks for Per group', () => {
    setGroupOnBase('rings', true)
    setMagicBaseMode('never')
    expect(opens(fixture('items/magic-ring.txt')).start).toBe('category')
    setGroupOnBase('rings', false)
    setMagicBaseMode('always')
    expect(opens(fixture('items/magic-ring.txt')).start).toBe('base')
    setMagicBaseMode('group')
    expect(opens(fixture('items/magic-ring.txt')).start).toBe('category')
  })

  it('leaves rares, fractured items and the Base item search alone', () => {
    setMagicBaseMode('never')
    // Fractured: starts on the base, not marked, whatever is saved.
    expect(opens(FRACTURED_CIRCLET)).toMatchObject({ start: 'base', group: undefined, baseItem: 'base' })
    setMagicBaseMode('always')
    expect(opens(fixture('items/rare-ring.txt'))).toMatchObject({ start: 'category', group: undefined })
  })
})

describe('magic gear start (PoE 2)', () => {
  it('a PoE 2 magic ring and two-hand mace follow the same choice', async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    expect(opens(fixture('poe2/MagicRingLifeCast.txt'))).toMatchObject({ start: 'category', group: 'rings' })
    expect(opens(fixture('poe2/MagicItem.txt'))).toMatchObject({ start: 'category', group: 'weapons' })
    setGroupOnBase('weapons', true)
    expect(opens(fixture('poe2/MagicItem.txt')).start).toBe('base')
    expect(opens(fixture('poe2/MagicRingLifeCast.txt')).start).toBe('category')
    setMagicBaseMode('always')
    expect(opens(fixture('poe2/MagicRingLifeCast.txt')).start).toBe('base')
    setMagicBaseMode('never')
    expect(opens(fixture('poe2/MagicItem.txt')).start).toBe('category')
    expect(opens(fixture('poe2/RareRingResLife.txt')).group).toBeUndefined()
  })
})
