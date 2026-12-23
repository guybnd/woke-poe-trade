// What each control on the Loot tab and in the Alt+F card writes to the
// settings, and the page names each of them says: the page's and the card's own
// functions run as the app runs them (no DOM). Both games, with their own sections.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import { createSSRApp, effectScope, nextTick, reactive, ref, shallowReactive, shallowRef, ssrContextKey } from 'vue'
import type { EffectScope } from 'vue'
import CurrencyCard from '@/web/woke/loot-filter/CurrencyCard.vue'
import CurrencyTab from '@/web/woke/loot-filter/CurrencyTab.vue'
import { alwaysLists, byPage, resetAlways } from '@/web/woke/loot-filter/always-on'
import { useCardUndo } from '@/web/woke/loot-filter/card-undo'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { sectionBackTo, sectionLookSet } from '@/web/woke/loot-filter/currency-edit'
import type { CurrencyItem } from '@/web/woke/loot-filter/loot-item'
import type { CurrencySettings } from '@/web/woke/loot-filter/currency-settings'
import type { LootKind } from '@/web/woke/loot-filter/loot-sections'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import type { LootGame } from '@/web/woke/loot-filter/loot-game'
import type { Settings } from '@/web/woke/loot-filter/timeline'

// Just enough of a page for the modules both files load. Nothing is drawn, so
// the UI kit and the parts they show (which pull the whole overlay in) aren't loaded.
vi.hoisted(() => {
  vi.stubGlobal('document', { createElement: () => ({}), documentElement: { style: { setProperty () {} }, dataset: {}, setAttribute () {} }, addEventListener () {} })
  vi.stubGlobal('window', { addEventListener () {}, removeEventListener () {}, innerWidth: 1920, innerHeight: 1080, matchMedia: () => ({ matches: false, addEventListener () {} }) })
})
vi.mock('@/web/woke/ui', () => Object.fromEntries(['WButton', 'WChip', 'WIcon', 'WInfo', 'WItemRow', 'WPrice', 'WToggle', 'vItemTip', 'openMenu'].map(k => [k, {}])))
vi.mock('@/web/overlay/widget-registry', () => ({ registry: { widgets: [], getWidgetComponent: () => null } }))
vi.mock('@/web/woke/loot-filter/ExceptionalUniques.vue', () => ({ default: {} }))
vi.mock('@/web/woke/loot-filter/CurrencyPile.vue', () => ({ default: {} }))
vi.mock('@/web/woke/loot-filter/MapsPile.vue', () => ({ default: {} }))
vi.mock('@/web/woke/loot-filter/StateChip.vue', () => ({ default: {} }))
vi.mock('@/web/woke/loot-filter/LabelPreview.vue', () => ({ default: {} }))
vi.mock('@/web/woke/loot-filter/StyleEditor.vue', () => ({ default: {} }))
vi.mock('@/web/woke/loot-filter/StepRuler.vue', () => ({ default: {} }))
vi.mock('@/web/woke/loot-filter/BiasSlider.vue', () => ({ default: {} }))
vi.mock('@/web/woke/loot-filter/StrictnessSlider.vue', () => ({ default: {} }))
vi.mock('@/web/woke/loot-filter/CanBeList.vue', () => ({ default: {} }))
vi.mock('@/web/woke/loot-filter/LootRuler.vue', () => ({ default: {} }))
vi.mock('@/web/woke/loot-filter/LabelParts.vue', () => ({ default: {} }))
vi.mock('@/web/woke/loot-filter/MapTierSlider.vue', () => ({ default: {} }))

const item = (name: string, cat: string, more: Partial<CurrencyItem> = {}) => ({ name, cat, chaos: 1, full: 20, est: false, type: 'currency', cls: 'Stackable Currency', ...more }) as CurrencyItem

// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Bindings = Record<string, any>
const scopes: EffectScope[] = []
function run (comp: unknown, props: object): Bindings {
  // setup() outside a mounted component: inject and the unmount hooks only warn.
  const quiet = vi.spyOn(console, 'warn').mockImplementation(() => {})
  const scope = effectScope()
  scopes.push(scope)
  const ctx = { emit: () => {}, expose: () => {}, attrs: {}, slots: {} }
  const app = createSSRApp({}).provide(ssrContextKey, {})
  const out = app.runWithContext(() => scope.run(() => (comp as { setup: (p: unknown, c: unknown) => Bindings }).setup(props, ctx)))!
  quiet.mockRestore()
  return out
}
function setup (edit: (c: CurrencySettings) => void = () => {}) {
  const currency = defaultCurrency()
  edit(currency)
  const config = reactive({ presets: { currency }, safetyNet: { minChaos: 5 } })
  const store = {
    doc: shallowRef(null),
    prices: { lootLookup: shallowRef(null), lookup: shallowRef(null), items: shallowRef([]), currentLeague: ref('Test'), breakdown: shallowRef(null), doubt: () => false },
    stepHold: shallowRef(null),
    liveCurrency: { get value () { return config.presets.currency } },
    currencyItems: shallowRef([]),
    currencyRules: ref(0),
    currencyChars: ref(0)
  }
  return {
    c: config.presets.currency as CurrencySettings,
    tab: (kind: LootKind = 'currency') => run(CurrencyTab, shallowReactive({ store, config, kind, focusItem: null, topTo: undefined, onlyCat: undefined })),
    card: (row: CurrencyItem) => run(CurrencyCard, shallowReactive({ store, config, row }))
  }
}
afterAll(() => { for (const s of scopes) s.stop() })

interface Game {
  game: LootGame
  // A By price section, an Always by default one, and a page with sections.
  auto: string
  always: string
  // Two real items of `auto`, and one of `always`.
  a: string
  b: string
  shown: string
}
const GAMES: Game[] = [
  { game: 'poe1', auto: 'essences', always: 'uniqboss', a: 'Deafening Essence of Greed', b: 'Shrieking Essence of Greed', shown: 'Mageblood' },
  { game: 'poe2', auto: 'essences2', always: 'gemskill2', a: 'Greater Essence of the Body', b: 'Essence of the Body', shown: 'Uncut Skill Gem' }
]

describe.each(GAMES)('what the Loot tab and the card write, $game', ({ game, auto, always, a, b, shown }) => {
  beforeAll(() => { lootGame.value = game })
  afterAll(() => { lootGame.value = 'poe1' })

  it('a section mode: kept when it differs from the section\'s own default, dropped when it is that', () => {
    const s = setup(c => { c.catMode = { oils: 'off' } })
    const tab = s.tab()
    tab.setCatMode(auto, 'always')
    tab.setCatMode(always, 'auto')
    expect(s.c.catMode).toEqual({ oils: 'off', [auto]: 'always', [always]: 'auto' })
    tab.setCatMode(auto, 'auto')
    tab.setCatMode(always, 'always')
    expect(s.c.catMode).toEqual({ oils: 'off' })

    const cardAuto = s.card(item(a, auto))
    const cardAlways = s.card(item(shown, always))
    cardAuto.setSecMode('off')
    cardAlways.setSecMode('auto')
    expect(s.c.catMode).toEqual({ oils: 'off', [auto]: 'off', [always]: 'auto' })
    cardAuto.setSecMode('auto')
    cardAlways.setSecMode('always')
    expect(s.c.catMode).toEqual({ oils: 'off' })
  })

  it('normal maps\' Show it: From tier leaves nothing', () => {
    const s = setup()
    for (const at of [s.tab('maps'), s.card(item(a, auto))]) {
      for (const v of ['auto', 'always', 'off'] as const) {
        at.setMapNormal(v)
        expect(s.c.mapNormal).toBe(v)
      }
      at.setMapNormal('tier')
      expect('mapNormal' in s.c).toBe(false)
    }
  })

  it('a price bias: 100% leaves nothing', () => {
    const s = setup(c => { c.bias = { oils: 80 } })
    const tab = s.tab()
    const card = s.card(item(a, auto))
    tab.setBias(auto, 150)
    expect(s.c.bias).toEqual({ oils: 80, [auto]: 150 })
    tab.setBias(auto, 100)
    expect(s.c.bias).toEqual({ oils: 80 })
    card.setSecPct(50)
    expect(s.c.bias).toEqual({ oils: 80, [auto]: 50 })
    card.setSecPct(100)
    expect(s.c.bias).toEqual({ oils: 80 })
    // The item's own is a factor on its edit.
    card.setItemPct(150)
    expect(s.c.items).toEqual({ [a]: { mult: 1.5 } })
    card.setItemPct(100)
    expect(s.c.items).toEqual({})
  })

  it('steps off: no step off is a setting of its own, null follows the one above', () => {
    const s = setup(c => { c.offBy = { all: [2] } })
    const tab = s.tab()
    tab.setOff(auto, [])
    expect(s.c.offBy).toEqual({ all: [2], [auto]: [] })
    tab.setOff(auto, [1, 2])
    expect(s.c.offBy).toEqual({ all: [2], [auto]: [1, 2] })
    tab.setOff(auto, null)
    expect(s.c.offBy).toEqual({ all: [2] })
  })

  it('a ruler, and a section back to its page\'s settings', () => {
    const s = setup(c => { c.rulers = {} })
    const tab = s.tab()
    tab.setRuler(auto, [1, 2, 3, 4, 5])
    tab.setOff(auto, [1])
    tab.setBias(auto, 150)
    expect(s.c.rulers).toEqual({ [auto]: [1, 2, 3, 4, 5] })
    tab.resetSec(auto)
    expect(s.c.rulers).toEqual({})
    expect(s.c.offBy).toEqual({ all: [] })
    expect(s.c.bias).toEqual({})
  })

  it('a step\'s look: an empty one leaves nothing, a patch goes on top', () => {
    const s = setup()
    const tab = s.tab()
    tab.setStepPatch(3, { fontSize: 40, text: [1, 2, 3, 255] })
    tab.setStepPatch(3, { sound: null })
    expect(s.c.steps).toEqual({ 3: { fontSize: 40, sound: null } })
    tab.setStepPatch(4, { text: [1, 2, 3, 255] })
    expect(s.c.steps).toEqual({ 3: { fontSize: 40, sound: null } })
    tab.setStepPatch(3, null)
    expect(s.c.steps).toEqual({})
  })

  it('a section\'s look: a patch goes on top, null takes it back', () => {
    const s = setup()
    const tab = s.tab()
    const card = s.card(item(a, auto))
    tab.setCatLook(auto, { text: [1, 2, 3, 255] })
    card.setSecLook({ fontSize: 40 })
    expect(s.c.cats).toEqual({ [auto]: { text: [1, 2, 3, 255], fontSize: 40 } })
    card.setSecLook(null)
    expect(s.c.cats).toEqual({})
    card.setSecLook({ fontSize: 40 })
    tab.setCatLook(auto, null)
    expect(s.c.cats).toEqual({})
  })

  it('the palette and gold\'s Small: the default leaves nothing', () => {
    const s = setup()
    const tab = s.tab()
    tab.setPalette('vivid')
    tab.setGoldSmall(true)
    expect([s.c.palette, s.c.goldSmall]).toEqual(['vivid', true])
    tab.setPalette('classic')
    tab.setGoldSmall(false)
    expect(['palette', 'goldSmall'].filter(k => s.c[k as 'mapLook'] != null)).toEqual([])
  })

  // The Chase uniques and Special maps style menus are gone; what they saved
  // still colours the section until its look is reset.
  it('a style saved from an old menu stays through a change and goes with a reset', () => {
    const s = setup(c => { c.chaseLook = 'T1'; c.mapLook = 'dark'; c.cats = { [auto]: { fontSize: 41 } } })
    const tab = s.tab()
    expect(['uniqchase', 'maporig', 'mapnormal', auto, 'orbs2'].map(k => sectionLookSet(s.c, k))).toEqual([true, true, false, true, false])
    tab.setCatLook('uniqchase', { fontSize: 40 })
    expect(s.c.chaseLook).toBe('T1')
    tab.setCatLook(auto, null)
    expect([s.c.chaseLook, s.c.mapLook]).toEqual(['T1', 'dark'])
    tab.setCatLook('uniqchase', null)
    expect([s.c.chaseLook, s.c.mapLook, s.c.cats]).toEqual([undefined, 'dark', {}])
    expect(sectionBackTo(s.c, 'maporig')).toContain('every special map')
    tab.setCatLook('maporig', null)
    expect(['chaseLook', 'mapLook'].filter(k => s.c[k as 'mapLook'] != null)).toEqual([])
  })

  it('an item\'s edit: Collecting, the pin and Show it, and no empty edit left', () => {
    const s = setup(c => { c.items = { [b]: { price: 3 } } })
    const tab = s.tab()
    const card = s.card(item(a, auto))
    for (const collect of [() => tab.toggleCollect(a), () => card.toggleCollect()]) {
      collect()
      expect(s.c.items).toEqual({ [b]: { price: 3 }, [a]: { min: 2 } })
      collect()
      expect(s.c.items).toEqual({ [b]: { price: 3 } })
    }
    tab.toggleCollect(b)
    tab.toggleCollect(b)
    expect(s.c.items).toEqual({ [b]: { price: 3 } })
    tab.togglePin(a)
    expect(s.c.items[a]).toEqual({ supply: 1 })
    tab.togglePin(a)
    expect(s.c.items).toEqual({ [b]: { price: 3 } })
    card.setMode('off')
    expect(s.c.items[a]).toEqual({ step: 0 })
    card.setMode('always')
    expect(s.c.items[a]).toEqual({ supply: 1 })
    card.setAt('4')
    expect(s.c.items[a]).toEqual({ step: 4 })
    card.setMode('auto')
    expect(s.c.items).toEqual({ [b]: { price: 3 } })
  })

  it('Show it for a whole sub-group: other edits stay, Mixed does nothing', () => {
    const s = setup(c => { c.items = { [a]: { step: 3, price: 9 }, [b]: { supply: 5 } } })
    const tab = s.tab()
    const list = [{ it: item(a, auto) }, { it: item(b, auto) }]
    tab.setSubMode(list, 'mixed')
    expect(s.c.items).toEqual({ [a]: { step: 3, price: 9 }, [b]: { supply: 5 } })
    tab.setSubMode(list, 'off')
    expect(s.c.items).toEqual({ [a]: { price: 9, step: 0 }, [b]: { supply: 5, step: 0 } })
    tab.setSubMode(list, 'always')
    expect(s.c.items).toEqual({ [a]: { price: 9, supply: 1 }, [b]: { supply: 1 } })
    tab.setSubMode(list, 'auto')
    expect(s.c.items).toEqual({ [a]: { price: 9 } })
  })

  it('Always on: Reset takes back a supply, Collecting, steps off and a ruler', () => {
    const s = setup(c => {
      c.items = { [a]: { supply: 5, price: 2 }, [b]: { min: 2 } }
      c.offBy = { all: [], [auto]: [1] }
      c.rulers = { [auto]: [1, 2, 3, 4, 5] }
      c.catMode = { [always]: 'off' }
    })
    const l = alwaysLists(s.c, [item(a, auto), item(b, auto)])
    for (const r of [...l.shown, ...l.hidden].flatMap(g => g.rows)) if (r.mine) resetAlways(s.c, r)
    expect(s.c).toMatchObject({ items: { [a]: { price: 2 } }, offBy: { all: [] }, rulers: {}, catMode: {} })
    expect([s.c.items, s.c.offBy, s.c.rulers, s.c.catMode].map(x => Object.keys(x))).toEqual([[a], ['all'], [], []])
  })

  it('the card\'s Undo takes back the card\'s change and leaves the tab\'s earlier ones', async () => {
    const s = setup()
    s.tab().setBias(auto, 150)
    const timeline = ref(0)
    const copy = () => JSON.parse(JSON.stringify(s.c)) as CurrencySettings
    const host = { settleSteps: () => {}, settingsNow: copy, timeline, settingsRev: ref(0), restoreSettings: (to: CurrencySettings) => { for (const k of Object.keys(s.c)) if (!(k in to)) Reflect.deleteProperty(s.c, k); Object.assign(s.c, to) }, describeChange: () => 'change' }
    const scope = effectScope()
    scopes.push(scope)
    const undo = scope.run(() => useCardUndo(host, () => a))!
    const card = s.card(item(a, auto))
    const before = copy()
    card.setSecMode('off')
    timeline.value++
    card.setMapNormal('always')
    timeline.value++
    expect(undo.steps.value).toHaveLength(2)
    undo.undo()
    undo.undo()
    expect(s.c).toEqual(before)
    expect(undo.canUndo.value).toBe(false)
    expect(s.c.bias).toEqual({ [auto]: 150 })
    // A mode set and put back leaves nothing to undo.
    card.setSecMode('off')
    timeline.value++
    card.setSecMode('auto')
    timeline.value++
    await nextTick()
    expect(undo.canUndo.value).toBe(false)
  })
})

describe('page names, as each screen words them today', () => {
  const KINDS: LootKind[] = ['currency', 'gold', 'fragments', 'cards', 'uniques', 'gems', 'maps', 'jewels', 'league', 'special', 'flasks']
  // A section of each page.
  const CAT: Record<LootKind, string> = { currency: 'orbs', gold: 'gold', fragments: 'invites', cards: 'cardcur', uniques: 'uniqplain', gems: 'gemexc', maps: 'mapblight', jewels: 'jewplain', league: 'lgexped', special: 'sgveil', flasks: 'flasklife' }

  it('the Loot page', () => {
    const says = KINDS.map(k => setup().tab(k))
    expect(says.map(t => t.PAGE_LABEL)).toEqual(['Currency', 'Gold', 'Fragments', 'Divination cards', 'Uniques', 'Gems', 'Special maps', 'Jewels', 'League items', 'Special gear', 'Life and mana flasks'])
    const words = ['currency', 'gold', 'fragments', 'divination cards', 'uniques', 'gems', 'special maps', 'jewels', 'league items', 'special gear', 'life and mana flasks']
    expect(says.map(t => t.emptyText.value)).toEqual(words.map(w => `Start your loot filter to see its ${w}.`))
    expect(says.slice(1).map(t => t.TOGGLE_NAME)).toEqual(words.slice(1).map(w => `Prices decide endgame currency and ${w}`))
    for (const [i, t] of says.entries()) if (KINDS[i] !== 'gold') expect(t.INFO).toContain(`${words[i]} show by`)
  })

  it('the card: its rule path, and who turned a step off', () => {
    const cards = KINDS.map(k => setup(c => { c.offBy = { all: [], [k]: [1] } }).card(item('Divine Orb', CAT[k])))
    expect(cards.map(t => t.pageName.value)).toEqual(['Currency', 'Gold', 'Fragments', 'Divination cards', 'Uniques', 'Gems', 'Maps', 'Jewels', 'League items', 'Special gear', 'Flasks'])
    expect(cards.map(t => t.offWho.value)).toEqual(['Currency', 'Gold', 'Fragments', 'Divination cards', 'Uniques', 'Gems', 'Special maps', 'Jewels', 'League items', 'Special gear', 'Life and mana flasks'])
  })

  it('Always on', () => {
    const c = defaultCurrency()
    c.offBy = { all: [], ...Object.fromEntries(KINDS.map(k => [k, [1]])) }
    const names = Object.fromEntries(byPage(alwaysLists(c, []).shown).steps.map(r => [r.key.slice(4), r.name]))
    expect(names).toEqual({ currency: 'Currency page', gold: 'Gold', fragments: 'Fragments page', cards: 'Divination cards page', uniques: 'Uniques page', gems: 'Gems page', maps: 'Maps page', jewels: 'Jewels page', league: 'League items page', special: 'Special gear page', flasks: 'Flasks page' })
    c.items = Object.fromEntries(KINDS.map(k => [`Item ${k}`, { step: 5 as const }]))
    const pages = byPage(alwaysLists(c, KINDS.map(k => item(`Item ${k}`, CAT[k]))).shown, { only: true }).pages
    expect(Object.fromEntries(pages.map(p => [p.kind, p.name]))).toEqual({ currency: 'Currency', gold: 'Gold', fragments: 'Fragments', cards: 'Divination cards', uniques: 'Uniques', gems: 'Gems', maps: 'Maps', jewels: 'Jewels', league: 'League items', special: 'Special gear', flasks: 'Flasks' })
  })
})
