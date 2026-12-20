// The price check title bar's divine rate (pick 5 A, 2026-12-20): one chip in
// both games, "<divine> = N<unit>" in the player's price unit, a ladder of
// divine fractions on hover, the price unit menu on right-click, and no
// toggle of its own on left-click (PoE 2's old exalt/chaos flip is gone).
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createSSRApp, effectScope, h, shallowRef } from 'vue'
import { renderToString, type SSRContext } from 'vue/server-renderer'

// openMenu checks its target with instanceof Element.
vi.stubGlobal('Element', class {}) // eslint-disable-line @typescript-eslint/no-extraneous-class
const config: { woke?: Record<string, unknown>, widgets: Array<Record<string, unknown>> } = { widgets: [] }
vi.mock('@/web/Config', () => ({ AppConfig: () => config, saveConfig: () => {}, saveConfigQuietly: () => {} }))

// poe.ninja: the divine's chaos price and whether the first load is still on.
const divine = shallowRef<number | undefined>(undefined)
const loading = shallowRef(false)
vi.mock('@/web/background/Prices', () => ({ usePoeninja: () => ({ xchgRate: divine, initialLoading: () => loading.value }) }))

const { default: DivRateChip } = await import('@/web/woke/price-insight/DivRateChip.vue')
const { divRateView, DIV_LADDER } = await import('@/web/woke/price-insight/div-rate')
const { useDivRateChip, divRateCard } = await import('@/web/woke/price-insight/div-rate-chip')
const { setExaltRate, setSmallUnitPick, priceUnit } = await import('@/web/woke/ui/small-unit')
await import('@/web/woke/ui/price-unit-menu')
const { activeGame } = await import('@/web/woke/game')
const { menuState, closeMenu } = await import('@/web/woke/ui/layer')

// poe.ninja PoE 2: 1 div = 19.7 chaos = 275 exalted. PoE 1: 1 div = 180 chaos.
const DIV2 = 19.7
const EX2 = 19.7 / 275
const DIV1 = 180

// The chip (in the title bar) and its card (teleported to the page), as read:
// an image reads as [its alt] (a coin beside a unit has none), cells and rows
// end with a space, whitespace squeezed.
async function render () {
  const ctx: SSRContext = {}
  const html = await renderToString(createSSRApp({ render: () => h(DivRateChip) }), ctx)
  return { html, card: (ctx.teleports?.body ?? '').replace(/<!--[\s\S]*?-->/g, '') }
}
function read (html: string): string {
  return html.replace(/<!--[\s\S]*?-->/g, '').replace(/<img[^>]*alt="([^"]+)"[^>]*>/g, ' [$1]').replace(/<\/(td|tr)>/g, ' ').replace(/<[^>]+>/g, '')
    .replace(/&gt;/g, '>').replace(/\s+/g, ' ').trim()
}
async function chipText () { return read((await render()).html) }
async function ladderRows () {
  const { card } = await render()
  return [...card.matchAll(/<tr[\s\S]*?<\/tr>/g)].map(m => read(m[0]))
}
// A hover on the chip (its box: tests run without a DOM).
const target = { getBoundingClientRect: () => ({ left: 100, right: 180, top: 10, bottom: 30, width: 80, height: 20 }) }
const hover = () => useDivRateChip().show({ currentTarget: target } as never)

beforeEach(() => { config.woke = {}; divine.value = undefined; loading.value = false })
afterEach(() => {
  divRateCard.value = null
  setSmallUnitPick('ex'); setExaltRate(undefined)
  activeGame.value = 'poe1'; closeMenu()
})

function poe1 () { activeGame.value = 'poe1'; setExaltRate(undefined); divine.value = DIV1 }
function poe2 () { activeGame.value = 'poe2'; setExaltRate(EX2); divine.value = DIV2 }

describe('the chip text', () => {
  it('PoE 1, chaos (the default): a divine in chaos', async () => {
    poe1()
    expect(await chipText()).toBe('[Divine Orb]=180 c')
    expect((await render()).html).toContain('data-div-rate-unit="chaos"')
  })

  it('PoE 1, divines: still in chaos (a divine in divines says nothing)', async () => {
    poe1(); setSmallUnitPick('div')
    expect(await chipText()).toBe('[Divine Orb]=180 c')
  })

  it('PoE 2, exalted (the default): a divine in exalts', async () => {
    poe2()
    expect(await chipText()).toBe('[Divine Orb]=275 ex')
    expect((await render()).html).toContain('data-div-rate-unit="ex"')
  })

  it('PoE 2, chaos: a divine in chaos', async () => {
    poe2(); setSmallUnitPick('chaos')
    expect(await chipText()).toBe('[Divine Orb]=20 c')
  })

  it('PoE 2, divines: in exalts, the small unit under it', async () => {
    poe2(); setSmallUnitPick('div')
    expect(await chipText()).toBe('[Divine Orb]=275 ex')
  })

  it('PoE 2 before the exalt rate loads reads chaos', async () => {
    activeGame.value = 'poe2'; divine.value = DIV2
    expect(await chipText()).toBe('[Divine Orb]=20 c')
  })

  it('keeps data-testid, and no title (the hover is its own card, not a title card)', async () => {
    poe2()
    const { html } = await render()
    expect(html).toContain('data-testid="price-window-div-rate"')
    expect(html).not.toMatch(/<button[^>]*\stitle=/)
    expect(html).toContain('aria-label="A Divine Orb is 275 Exalted Orbs, from poe.ninja"')
  })

  it('keeps the spinner while prices load, and a spacer with no rate, so the title bar does not jump', async () => {
    loading.value = true
    const busy = (await render()).html
    expect(busy).not.toContain('price-window-div-rate')
    expect(busy).toContain('fa-dna fa-spin')
    loading.value = false
    const none = (await render()).html
    expect(none).not.toContain('price-window-div-rate')
    expect(none).toContain('class="w-8"')
  })
})

describe('clicks', () => {
  it('PoE 2: a left-click leaves the unit as it is (no exalt/chaos flip of its own)', async () => {
    poe2()
    const scope = effectScope()
    const chip = scope.run(() => useDivRateChip())!
    // The chip's only handlers: hover in/out, a press hides the card, right-click.
    expect(Object.keys(chip).sort()).toEqual(['card', 'hide', 'loading', 'onMenu', 'show', 'view'])
    hover()
    chip.hide()
    expect(chip.view.value!.unit).toBe('ex')
    expect(priceUnit.value).toBe('ex')
    expect(await chipText()).toBe('[Divine Orb]=275 ex')
    scope.stop()
  })

  it('a right-click opens the price unit menu every price has, and hides the card', () => {
    vi.useFakeTimers()
    poe2(); hover()
    useDivRateChip().onMenu({ clientX: 5, clientY: 6, target: null, defaultPrevented: false, preventDefault () {} } as never)
    vi.runAllTimers()
    vi.useRealTimers()
    expect(divRateCard.value).toBeNull()
    const items = menuState.value!.items
    expect(items.map(i => 'heading' in i ? i.heading : 'switch')).toEqual(['Prices in', 'switch'])
    expect('switch' in items[1] && items[1].options.map(o => [o.label, o.on])).toEqual([['Exalted', true], ['Chaos', false], ['Divines', false]])
  })

  it('PoE 1: the right-click menu offers Chaos and Divines', () => {
    vi.useFakeTimers()
    poe1()
    useDivRateChip().onMenu({ clientX: 5, clientY: 6, target: null, defaultPrevented: false, preventDefault () {} } as never)
    vi.runAllTimers()
    vi.useRealTimers()
    const sw = menuState.value!.items[1]
    expect('switch' in sw && sw.options.map(o => [o.label, o.on])).toEqual([['Chaos', true], ['Divines', false]])
  })
})

describe('the hover ladder', () => {
  it('shows only while hovered, in the app card (data-w-popup), floating outside the window', async () => {
    poe1()
    expect((await render()).card).not.toContain('price-window-div-ladder')
    hover()
    const { card } = await render()
    expect(card).toContain('data-testid="price-window-div-ladder"')
    expect(card).toContain('data-w-popup')
    expect(card).toMatch(/data-no-item-tip="[^"]+"/)
    expect(read(card)).toMatch(/^Divine Orb ?180 c/)
    expect(read(card)).toContain('From poe.ninja')
    useDivRateChip().hide()
    expect((await render()).card).not.toContain('price-window-div-ladder')
  })

  it('PoE 1: 0.1 to 0.9 div in chaos', async () => {
    poe1(); hover()
    expect(await ladderRows()).toEqual(['0.1 → 18 c', '0.2 → 36 c', '0.3 → 54 c', '0.5 → 90 c', '0.7 → 126 c', '0.9 → 162 c'])
  })

  it('PoE 1 with Divines picked: still chaos', async () => {
    poe1(); setSmallUnitPick('div'); hover()
    expect((await ladderRows())[0]).toBe('0.1 → 18 c')
  })

  it('PoE 2: in exalts, and in chaos once the unit is chaos', async () => {
    poe2(); hover()
    expect(await ladderRows()).toEqual(['0.1 → 28 ex', '0.2 → 55 ex', '0.3 → 83 ex', '0.5 → 138 ex', '0.7 → 193 ex', '0.9 → 248 ex'])
    setSmallUnitPick('chaos')
    expect(await ladderRows()).toEqual(['0.1 → 2 c', '0.2 → 3.9 c', '0.3 → 5.9 c', '0.5 → 9.9 c', '0.7 → 14 c', '0.9 → 18 c'])
  })

  it('the ladder is 0.1, 0.2, 0.3, 0.5, 0.7, 0.9 div; big rates get a thousands comma; no rate, no chip', () => {
    expect([...DIV_LADDER]).toEqual([0.1, 0.2, 0.3, 0.5, 0.7, 0.9])
    expect(divRateView({ game: 'poe1', unit: 'chaos', divine: 1436, exalt: undefined })!.text).toBe('1,436 c')
    expect(divRateView({ game: 'poe1', unit: 'chaos', divine: undefined, exalt: undefined })).toBeNull()
  })
})
