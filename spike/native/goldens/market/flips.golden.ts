// Today's Flips window over made-up prices and poe.ninja pages: every number
// and sentence of a tab, its best flip, and the weights list in Settings.
import { vi } from 'vitest'
import { reactive, ref, shallowRef } from 'vue'
import { mountSetup, settle, stubPage } from '../../../../renderer/test/helpers/mount-setup'
import { random, save } from './made'

let snap: any = null
let divine = 0
let pages: Record<string, any> = {}
stubPage()
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: new Proxy({}, { get: () => () => ({ abort () {}, catch () {}, then: undefined }) }) }))
vi.mock('@/web/background/Leagues', () => ({ useLeagues: () => ({ selectedId: ref('L') }) }))
vi.mock('@/web/background/Prices', () => ({ usePoeninja: () => ({ isLoading: ref(false), xchgRate: ref(divine), queuePricesFetch () {}, findPriceByQuery: () => null }) }))
vi.mock('@/web/woke/market/collector', () => ({ useMarketCollector: () => ({ revision: shallowRef(0) }) }))
vi.mock('@/web/woke/market/db', () => ({ latestSnapshots: async () => [snap] }))
vi.mock('@/web/woke/shared/zone', () => ({ useZone: () => reactive({ kind: 'town' }) }))
vi.mock('@/web/woke/shared/ninja-overview', async orig => ({
  ...await orig() as any,
  ninjaGet: async (url: string) => { const p = pages[new URL(`https://${url}`).searchParams.get('type')!]; if (!p) throw new Error('no'); return p }
}))
const Data = await import('@/assets/data')
const { default: Widget } = await import('@/web/woke/scarab-flip/WidgetScarabFlip.vue')
const F = await import('@/web/woke/scarab-flip/families')
const T = await import('@/web/woke/scarab-flip/tattoos')
const W = await import('@/web/woke/scarab-flip/family-weights')
const { splitJsonBlob } = await import('@/web/background/price-blob')
const { parseDenseChunks, findDivinePrice } = await import('@/web/woke/market/parse')
const { setSmallUnitPick, setDivineRate } = await import('@/web/woke/ui/small-unit')

const NAMES: Record<string, string[]> = {
  Currency: ['Divine Orb', ...Object.keys(W.CATALYST_WEIGHTS), 'Tainted Catalyst', 'Sinistral Catalyst', 'New Catalyst', 'Wild Crystallised Lifeforce', 'Vivid Crystallised Lifeforce', 'Primal Crystallised Lifeforce'],
  Thread: ['Frayed Thread', 'Legion Thread', 'Breach Thread', 'Abyss Thread', 'Blight Thread', 'Expedition Thread'],
  DeliriumOrb: [...Object.keys(W.DELIRIUM_WEIGHTS), 'Skittering Delirium Orb', 'Newest Delirium Orb'],
  Fossil: [...Object.keys(W.FOSSIL_WEIGHTS), 'Unheard Fossil'],
  Essence: [...['Whispering', 'Muttering', 'Weeping', 'Wailing', 'Screaming', 'Shrieking', 'Deafening'].flatMap(t => ['Anger', 'Doubt', 'Woe', 'Zeal', 'Dread'].map(n => `${t} Essence of ${n}`)), 'Essence of Horror', 'Remnant of Corruption'],
  Oil: ['Clear', 'Sepia', 'Amber', 'Verdant', 'Teal', 'Azure', 'Indigo', 'Violet', 'Crimson', 'Black', 'Opalescent', 'Silver', 'Golden', 'Tainted'].map(t => `${t} Oil`),
  Runegraft: [...Object.keys(W.RUNEGRAFT_WEIGHTS), 'Runegraft of the New'],
  Tattoo: [...T.TATTOO_TRIBES.slice(0, 4).flatMap(t => T.tribeTattoos(t)), 'Journey Tattoo of Body', 'Tattoo of the Kitava Nobody', 'Loyalty Tattoo of Kaom']
}
const KINDS = Object.keys(NAMES)

it('writes the flips', async () => {
  Data.useGameData('poe1')
  const r = random(51)
  const lines: unknown[] = []
  for (let n = 0; n < 220; n++) {
    divine = r.one([20, 150.4, 187.25, 999.6])
    const some = r.one([0.3, 0.9, 1])
    const scale = r.one([1, 1, 0.01])
    const price = () => r.one([0.02, 0.4, 0.9, 1, 1.5, 2, 3.5, 12, 87.25, 240, 3000]) * (r.rnd() < 0.2 ? 1 : 0.5 + r.rnd()) * scale
    const cats = KINDS.filter(k => k === 'Currency' || r.rnd() < 0.85).map(type => ({
      type,
      lines: NAMES[type].filter(x => x === 'Divine Orb' || r.rnd() < (/Lifeforce/.test(x) ? 0.85 : some)).flatMap(name => {
        const one = () => ({ name, chaos: name === 'Divine Orb' ? divine : /Lifeforce/.test(name) ? 0.01 + r.rnd() * 0.05 : price(), graph: r.one([[1, 2, 3, 4, 5, 6, 7], [0, 1, 0, 2, 1, 900, 950], [null, null, null, null, 0, 1, 2]]) })
        return r.rnd() < 0.03 ? [one(), one()] : [one()]
      })
    }))
    if (r.rnd() < 0.03) cats.splice(1)
    const text = JSON.stringify({ live: true, overviews: cats })
    const items = parseDenseChunks(splitJsonBlob(text) as any)
    snap = { league: 'L', ts: Date.UTC(2026, 11, 20), divine: findDivinePrice(items), items }
    pages = Object.fromEntries(KINDS.filter(() => r.rnd() < 0.75).map(type => {
      const names = r.rnd() < 0.05 ? ['Something Else'] : [...NAMES[type], 'Something Else'].filter(() => r.rnd() < 0.9)
      return [type, r.rnd() < 0.04 ? { odd: 1 } : {
        core: { primary: r.rnd() < 0.05 ? 'divine' : 'chaos' }, items: names.map((name, i) => ({ id: `i${i}`, name })),
        lines: names.map((name, i) => ({ id: `i${i}`, primaryValue: r.rnd() < 0.03 ? 0 : /Lifeforce/.test(name) ? 0.02 : price(), ...(r.rnd() < 0.95 ? { volumePrimaryValue: r.one([0, 0.5, 1, 30, 400, 9000]) * (0.5 + r.rnd()) } : {}) }))
      }]
    }))
    const family = n < 8 * 12 ? F.FAMILIES[n % 8] : r.one(F.FAMILIES)
    const own = (f: any) => Object.fromEntries((NAMES[f.ninjaType]).filter(x => f.match(x) && r.rnd() < 0.3).map(x => [x, r.one([0, 1, 0.1, 5, -1, null])]))
    const tool: any = {
      wmId: 1, wmType: 'woke-scarab-flip', wmTitle: 'Flips', wmFlags: [], wmWants: 'show', anchor: {},
      tab: r.one(['buy', 'odds', 'rare']), sellDiscount: r.one([0, 0, 5, 10, 20]), reroll: r.rnd() < 0.4, hideUntraded: r.rnd() < 0.7, family: family.id,
      methods: { [family.id]: r.one(family.methods).id },
      ...(r.rnd() < 0.3 ? { lifeforcePerItem: r.one([10, 45, 0, 3000]) } : {}),
      ...(r.rnd() < 0.4 ? { weights: { [family.id]: own(family), fossils: own(F.familyById('fossils')) } } : {}),
      ...(r.rnd() < 0.6 ? { sort: { key: r.one(['item', 'price', 'profit', 'supply', 'odd']), dir: r.one(['asc', 'desc']) } } : {})
    }
    const unit = r.one(['chaos', 'chaos', 'div'] as const)
    setSmallUnitPick(unit)
    setDivineRate(divine)
    const m = mountSetup(Widget, { config: reactive(JSON.parse(JSON.stringify(tool))) }, { wm: { active: ref(true), show () {}, hide () {}, size: ref({ width: 1920, height: 1080 }) } })
    await settle(4)
    const s = m.state
    const row = (x: any) => ({ name: x.name, item: x.from ?? x.name, into: x.into ?? null, chaos: x.chaos, share: x.share ?? 0, source: x.weightSource ?? 'sample', traded: x.tradedChaos, supply: x.supplyPerDay, profit: x.profit, each: x.profitEach, day: x.profitPerDay, rare: x.rare ?? false, cheap: x.rareCheap ?? false })
    const tat = (t: any) => t && [t.name, t.chaos, t.share, t.tradedChaos, !!t.unpriced]
    const f = s.flip
    const names = [...new Set(items.map((i: any) => i.name as string))]
    const weights = tool.weights?.[s.family.id]
    const first = F.weightRows(s.family, names, weights)
    lines.push({
      text, pages, tool, unit, families: s.families.map((x: any) => x.id), family: s.family.id, method: s.method.id, view: s.view, views: s.views, sort: s.sort,
      kind: f?.kind ?? null, rows: f?.kind === 'pool' ? f.model.rows.map(row) : f?.kind === 'upgrade' ? f.rows.map(row) : null,
      pool: f?.kind === 'pool' ? [f.model.recipeValue, f.model.typicalRare, f.cost, s.unpriced, f.model.unrated] : null,
      range: f?.kind === 'range' ? f.rows.map((x: any) => [x.name, x.chaos, x.cost, x.low.name, x.low.chaos, x.high.name, x.high.chaos, x.tradedChaos, s.spanText(x.low.chaos, x.high.chaos)]) : null,
      tribes: f?.kind === 'tribes' ? f.rows.map((x: any) => [x.tribe, x.average, x.tattoos.map(tat), tat(x.cheapest) ?? null, x.profitEach, x.supplyPerDay, x.unpriced, x.tattoos.map((t: any) => s.signedAmount(T.tattooProfitEach(x, t.chaos)))]) : null,
      bestTribe: s.bestTribe?.tribe ?? null, buy: s.buy.map((x: any) => x.name), short: s.buy.map((x: any) => F.shortName(x.name)), rare: s.rareCheap.map((x: any) => x.name),
      odds: s.odds, volume: s.hasVolume, best: s.best && [s.best.family.id, s.best.method.id, s.best.name, s.best.item, s.best.profitEach, s.best.profitPerDay],
      strip: s.recipe, verdict: s.verdict, line: s.recipe ? s.verdictLine : null, notes: s.notes.map((x: any) => [x.item ?? null, x.label, x.title, !!x.warn]),
      cells: s.oddsCells.map((c: any) => [c.label, c.slot === 'avg' ? s.fmt(s.odds.saleValue) : c.slot === 'half' ? s.fmt(s.odds.medianResult) : c.slot === 'safe' ? s.fmt(s.safeLine) : c.value, c.title, c.tone === 'gold']),
      columns: s.buyColumns.map((c: any) => [c.key, c.label, c.title ?? '']), source: s.sourceChip, title: s.footerTitle,
      weights: first.map(w => [w.name, w.percent, w.source]), names, weigh: first.length ? [first[0].name, 12.5, F.weightForPercent(s.family, names, weights, first[0].name, 12.5)] : null
    })
    m.unmount()
  }
  save('flips-poe1', lines)
})
