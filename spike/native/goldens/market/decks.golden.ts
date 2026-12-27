// Today's Stacked decks window over made-up prices and sessions: the session
// that goes on, the past ones, and each of them opened.
import { vi } from 'vitest'
import { reactive, ref, shallowRef } from 'vue'
import { mountSetup, settle, stubPage } from '../../../../renderer/test/helpers/mount-setup'
import { random, save } from './made'

let rows = new Map<string, any>()
let divine: number | null = null
let days = 7
let at: number | null = 1
let records: any[] = []
stubPage()
vi.stubGlobal('sessionStorage', { getItem: () => null, setItem () {} })
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: new Proxy({}, { get: () => () => ({ abort () {}, catch () {}, then: undefined }) }) }))
vi.mock('@/web/background/Leagues', () => ({ useLeagues: () => ({ selectedId: ref('L') }) }))
vi.mock('@/web/background/Prices', () => ({ usePoeninja: () => ({ isLoading: ref(false), updatedAt: ref(at), xchgRate: ref(divine), queuePricesFetch () {}, findPriceByQuery: (q: any) => rows.get(`${q.ns}/${q.name}`) ?? null }) }))
vi.mock('@/web/woke/market/parse', async orig => ({ ...await orig() as any, loadedDays: () => days }))
vi.mock('@/web/woke/shared/game-log', () => ({ followGameLog () {}, onGameLog () {} }))
vi.mock('@/web/woke/stacked-decks/store', () => ({ useDeckStore: () => ({ records: shallowRef(records), loaded: ref(true), error: ref(''), load: async () => {}, save: async () => {}, remove: async () => {} }) }))
const app = reactive({ widgets: [] as any[] })
vi.mock('@/web/Config', async orig => ({ ...await orig() as any, AppConfig: () => app, saveConfig () {} }))
const Data = await import('@/assets/data')
const { default: Widget } = await import('@/web/woke/stacked-decks/WidgetStackedDecks.vue')
const { default: Summary } = await import('@/web/woke/stacked-decks/DeckSummary.vue')
const { default: History } = await import('@/web/woke/stacked-decks/DeckHistory.vue')
const { default: Own } = await import('@/web/woke/stacked-decks/OwnAverageLine.vue')
const { default: CardLine } = await import('@/web/woke/stacked-decks/CardLine.vue')
const { luckText } = await import('@/web/woke/stacked-decks/deck')
const { splitJsonBlob } = await import('@/web/background/price-blob')
const P = await import('@/web/woke/market/parse')
const { setSmallUnitPick, setDivineRate } = await import('@/web/woke/ui/small-unit')
const W = (await import('@/web/woke/stacked-decks/pl-weights.json')).default

const ALL = Object.entries(W.weights as Record<string, number>)
const SUM = ALL.reduce((n, c) => n + c[1], 0)
const NEW = ['The Newest Card', "Zeal's Éclat", 'A Card']

function summary (props: any) {
  const m = mountSetup(Summary, { ...props, editable: true })
  const s = m.state
  const title = (r: any) => {
    const l = mountSetup(CardLine, { row: r, divine: props.divine, held: s.heldOf(r.name), title: s.priceTitle(r.name, r.each), editable: true })
    const t = l.state.valueTitle ?? null
    l.unmount()
    return t
  }
  const row = (r: any) => [r.name, r.qty, r.each, r.total, !!r.mine, !!r.out, title(r), !!s.heldOf(r.name) && !r.mine]
  const t = s.t
  const out = {
    decks: t.decks, spent: t.spent, got: t.got, result: t.result, withoutTop: t.withoutTop, top: t.top?.name ?? null, unpriced: t.unpriced,
    texts: [t.spent != null ? s.money(t.spent) : null, s.money(t.got), t.result != null ? s.signed(t.result) : null, t.withoutTop != null ? s.signed(t.withoutTop) : null, s.money(t.cheapChaos)],
    rows: t.rows.map(row), cheap: t.cheap.map(row), chart: s.chart, unlisted: s.notes.unlisted ? [s.notes.unlisted, s.unlistedTitle] : null, held: s.notes.held ? [s.notes.held, s.heldTitle] : null,
    fold: t.cheap.length ? `${t.cheapQty.toLocaleString('en-US')} ${t.cheapQty === 1 ? 'card' : 'cards'} under ${s.cutOff}${props.filter.count ? '' : ' · not counted'}` : null, foldTitle: s.cheapTitle,
    luck: props.luck ? [props.luck.expectedPerDeck, props.luck.gotPerDeck, props.luck.percentile, props.luck.scale, props.luck.ownDecks, s.rank.text, s.rank.lucky, luckText(props.luck.percentile), s.luckInfo] : null
  }
  m.unmount()
  return out
}

it('writes the decks', async () => {
  Data.useGameData('poe1')
  const r = random(77)
  const lines: unknown[] = []
  const BASE = Date.UTC(2026, 11, 20)
  for (let n = 0; n < 60; n++) {
    divine = r.one([150.4, 187.25, 20, 999.6])
    const deck = r.rnd() < 0.08 ? null : r.one([0.8, 2.4, 3.1, 40])
    const listed = r.one([0.5, 0.85, 1])
    const price = () => r.one([0.02, 0.2, 0.5, 1, 1.9, 2, 3.5, 12, 87.25, 400, 3000]) * (0.5 + r.rnd())
    const graph = () => r.one([[1, 2, 3, 4, 5, 6, 7], [1, 2, 3, 4, 5, 6, 7], [0, 1, 0, 2, 1, 900, 950], [null, null, null, null, 0, 1, 2], [null, null, null, null, null, null, 0], [], [0, 1, 0, 2, 1, 0, 8000]])
    const cards = [...ALL.filter(c => r.rnd() < listed).map(c => c[0]), ...NEW.slice(0, 1)]
    const text = n % 25 === 24 ? null : JSON.stringify({ live: true, overviews: [
      { type: 'Currency', lines: [{ name: 'Divine Orb', chaos: divine, graph: r.one([[1, 2, 3, 4, 5, 6, 7], [null, null, null, null, 0, 1, 2]]) }, ...(deck ? [{ name: 'Stacked Deck', chaos: deck, graph: [1, 2, 3, 4, 5, 6, 7] }] : [])] },
      { type: 'DivinationCard', lines: cards.map(name => ({ name, chaos: price(), ...(r.rnd() < 0.05 ? {} : { graph: graph() }) })) }
    ] })
    rows = new Map()
    if (text) {
      const all = JSON.parse(text).overviews
      for (const l of all[0].lines) rows.set(`ITEM/${l.name}`, l)
      for (const l of all[1].lines) rows.set(`DIVINATION_CARD/${l.name}`, l)
      days = (P as any).feedDays(splitJsonBlob(text))
      at = BASE
    } else { divine = null; at = null }
    const drawn = (count: number) => Array.from({ length: count }, () => {
      if (r.rnd() < 0.04) return r.one(NEW)
      if (r.rnd() < 0.05) return r.one(ALL)[0]
      let x = r.rnd() * SUM
      for (const [name, w] of ALL) if ((x -= w) <= 0) return name
      return ALL[0][0]
    })
    const edits = (draws: string[]) => r.rnd() < 0.5 ? {} : { edits: Object.fromEntries(Array.from({ length: 1 + r.upto(4) }, () => [r.one(draws), r.one([{ each: 5.5 }, { each: 0 }, { out: true }, { each: 0.3, out: true }])])) }
    const size = () => r.one([1, 3, 8, 40, 130, 400, ...(n % 20 === 7 ? [6000] : [])])
    const session = r.rnd() < 0.06 ? null : (() => { const draws = drawn(n % 33 === 5 ? 5200 : size()); return { id: `deck-${n.toString(36)}-abc`, league: 'L', startedAt: BASE, lastAt: BASE + 60_000, draws, deckChaos: r.one([null, 2.2, 3]), divine: r.one([null, 150, 190.5]), ...edits(draws) } })()
    records = Array.from({ length: r.upto(6) }, (_, i) => {
      const draws = drawn(size())
      const count = new Map<string, number>()
      for (const d of draws) count.set(d, (count.get(d) ?? 0) + 1)
      return { id: `deck-old-${i}`, league: r.one(['L', 'Old']), startedAt: BASE - (i + 1) * 9e6, endedAt: BASE - (i + 1) * 8e6, decks: draws.length, deckChaos: r.rnd() < 0.1 ? null : r.one([1.9, 2.6]), divine: r.one([null, 140, 200]), cards: [...count].map(([name, qty]) => ({ name, qty, chaos: r.rnd() < 0.15 ? null : r.rnd() < 0.7 ? rows.get(`DIVINATION_CARD/${name}`)?.chaos ?? null : price() })), draws, ...edits(draws) }
    })
    const tool: any = { wmId: 1, wmType: 'woke-stacked-decks', wmTitle: 'Stacked decks', wmFlags: [], wmWants: 'show', anchor: {}, session, seenUntil: Date.now(), seenLines: [], ended: [], hitDiv: 1, hitPopup: true, hitSound: false, ...(r.rnd() < 0.7 ? { cheapUnder: r.one([0, 0.5, 2, 5]) } : {}), ...(r.rnd() < 0.7 ? { countCheap: r.rnd() < 0.5 } : {}) }
    const unit = r.one(['chaos', 'chaos', 'div'] as const)
    setSmallUnitPick(unit)
    setDivineRate(divine)
    const config = reactive(JSON.parse(JSON.stringify(tool)))
    // Far from its end, whenever this is run.
    if (config.session) config.session.lastAt = Date.now()
    app.widgets = [config]
    const m = mountSetup(Widget, { config }, { wm: { active: ref(true), show () {}, hide () {}, size: ref({ width: 1920, height: 1080 }) } })
    await settle(3)
    const s = m.state
    const now = config.session && summary({ draws: config.session.draws, price: s.price, held: s.held, deckChaos: s.sessionDeck, divine: s.sessionDivine, filter: s.filter, luck: s.luck, edits: config.session.edits })
    const past: any = {}
    for (const u of ['chaos', 'div'] as const) {
      const h = mountSetup(History, { range: 'all', unit: u, league: 'L', now: BASE })
      await settle(1)
      const x = h.state
      past[u] = { rows: x.rows.map((q: any) => [q.r.id, q.r.decks, q.t.top?.name ?? null, q.t.result != null ? x.signed(q.t.result, q.r) : '—', q.t.result != null ? x.barWidth(q.t.result) : null]), decks: x.allDecks, result: x.allResult != null ? x.signed(x.allResult) : '—' }
      if (u === 'chaos') {
        past.open = records.map((q: any) => { x.openId = q.id; const o = x.open; return summary({ draws: o.draws, price: x.savedPrice(o), held: x.savedHeld(o), deckChaos: o.deckChaos, divine: o.divine, filter: x.filter, luck: x.openLuck, edits: o.edits }) })
      }
      h.unmount()
    }
    const o = mountSetup(Own, { records, price: s.price, deckChaos: s.deckChaos, divine: s.divine })
    const own = o.state.own && [o.state.own.decks, o.state.own.perDeck, o.state.own.perDeckTrimmed, o.state.money(o.state.own.perDeck), `From all ${o.state.own.decks.toLocaleString('en-US')} decks you've opened, at today's poe.ninja prices.${o.state.own.decks < 100 ? ' Still a small sample: under 100 decks one card can swing it.' : ''}`]
    o.unmount()
    lines.push({ text, tool, records, unit, now, past, own })
    m.unmount()
  }
  save('decks-poe1', lines)
})
