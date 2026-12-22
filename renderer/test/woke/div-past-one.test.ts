// A price worth a divine or more reads in divines on every screen, in both
// games and whatever unit is picked (Guy 2026-12-22: "whats the point of
// showing prices in like 25k ex"). Under a divine nothing changes, and a
// Divine Orb is never priced in itself.
import { afterEach, describe, expect, it, vi } from 'vitest'
import { createSSRApp, h } from 'vue'
import { renderToString } from 'vue/server-renderer'

vi.stubGlobal('Element', class {})
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ widgets: [] }), saveConfig: () => {}, saveConfigQuietly: () => {} }))

const { default: WPrice } = await import('@/web/woke/ui/WPrice.vue')
const { setDivineRate, setExaltRate, setSmallUnitPick } = await import('@/web/woke/ui/small-unit')
const { lootGame, lootFromShown, lootPriceText, lootToShown, lootUnit } = await import('@/web/woke/loot-filter/loot-game')

// poe.ninja, 2026-12-19. PoE 2: 1 div = 19.7c = 275 ex. PoE 1: 1 div = 180c.
const DIV2 = 19.7
const EX2 = 19.7 / 275
const DIV1 = 180
// PoE 2 1.0 Lineage supports on the Loot tab (Guy's screenshot, 22 Dec):
// Uul-Netol's Embrace 25,298 ex, Xoph's Pyre 4,630 ex; Orb of Annulment 70 ex.
const UUL = 25298 * EX2
const XOPH = 4630 * EX2
const ANNUL = 70 * EX2
// PoE 1: Mageblood 45,000c, Awakened Empower Support 1,200c, Orb of Annulment 45c.
const MAGEBLOOD = 45000
const EMPOWER = 1200

function poe2 (pick: 'ex' | 'chaos' | 'div') { lootGame.value = 'poe2'; setDivineRate(DIV2); setExaltRate(EX2); setSmallUnitPick(pick) }
function poe1 (pick: 'chaos' | 'div') { lootGame.value = 'poe1'; setDivineRate(DIV1); setExaltRate(undefined); setSmallUnitPick(pick) }

async function render (props: Record<string, unknown>) {
  const app = createSSRApp({ render: () => h(WPrice, props as never) })
  return (await renderToString(app)).replace(/<!--[\s\S]*?-->/g, '').replace(/<[^>]+alt="(\w+)"[^>]*>/g, ' [$1]').replace(/<[^>]+>/g, '').trim()
}

afterEach(() => { lootGame.value = 'poe1'; setSmallUnitPick('ex'); setDivineRate(undefined); setExaltRate(undefined) })

describe('Loot tab prices (both games)', () => {
  it('PoE 2 Exalted: Lineage supports in divines, cheap orbs in exalts', () => {
    poe2('ex')
    expect(lootPriceText(UUL)).toBe('92 div')
    expect(lootPriceText(XOPH)).toBe('17 div')
    expect(lootPriceText(ANNUL)).toBe('70 ex')
    // A Divine Orb's own price stays in exalts.
    expect(lootPriceText(DIV2, 'Divine Orb')).toBe('275 ex')
  })

  it('PoE 2 Chaos: 40c reads 2 div', () => {
    poe2('chaos')
    expect(lootPriceText(40)).toBe('2 div')
    expect(lootPriceText(2.5)).toBe('2.5c')
  })

  it('PoE 1 Chaos: Mageblood and Empower in divines, 45c stays', () => {
    poe1('chaos')
    expect(lootPriceText(MAGEBLOOD)).toBe('250 div')
    expect(lootPriceText(EMPOWER)).toBe('6.7 div')
    expect(lootPriceText(45)).toBe('45c')
    expect(lootPriceText(DIV1, 'Divine Orb')).toBe('180c')
  })

  it('a price typed where it reads in divines saves back in chaos', () => {
    poe1('chaos')
    expect(lootUnit(EMPOWER)).toBe('div')
    expect(lootFromShown(lootToShown(EMPOWER), lootUnit(EMPOWER))).toBeCloseTo(EMPOWER)
    expect(lootFromShown(7, 'div')).toBeCloseTo(7 * DIV1)
    // With no price given the unit is the pick, as before.
    expect(lootUnit()).toBe('c')
  })

  it('before poe.ninja is in: the small unit', () => {
    lootGame.value = 'poe2'; setSmallUnitPick('ex')
    expect(lootPriceText(UUL)).toBe('1,812c')
  })
})

describe('WPrice with no divine passed uses poe.ninja\'s', () => {
  it('PoE 2: Uul-Netol\'s Embrace reads 92 div', async () => {
    poe2('ex')
    expect(await render({ chaos: UUL })).toBe('92 [div]')
    expect(await render({ chaos: ANNUL })).toBe('70 [ex]')
  })

  it('PoE 1: Mageblood reads 250 div, 45c stays', async () => {
    poe1('chaos')
    expect(await render({ chaos: MAGEBLOOD })).toBe('250 [div]')
    expect(await render({ chaos: 45 })).toBe('45 [c]')
  })
})
