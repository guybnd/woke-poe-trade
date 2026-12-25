// Today's Disenchant window over made-up prices of the real uniques: the
// ranking under every filter, its words, listing counts and trade links.
import { vi } from 'vitest'
import { reactive, ref, shallowRef } from 'vue'
import { mountSetup, settle, stubPage } from '../../../../renderer/test/helpers/mount-setup'
import { loadGameData } from '../../../../renderer/test/helpers/game-data'
import { random, save } from './made'

let snap: any = null
let pages: Record<string, any> = {}
stubPage()
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: new Proxy({}, { get: () => () => ({ abort () {}, catch () {}, then: undefined }) }) }))
const league = ref('L')
vi.mock('@/web/background/Leagues', () => ({ useLeagues: () => ({ selectedId: league }) }))
vi.mock('@/web/woke/market/collector', () => ({ useMarketCollector: () => ({ revision }), useCollectorState: () => ({ revision }) }))
const revision = shallowRef(0)
vi.mock('@/web/woke/market/db', () => ({ latestSnapshots: async () => [snap] }))
vi.mock('@/web/woke/shared/ninja-overview', async orig => ({ ...await orig() as any, ninjaGet: async (url: string) => pages[new URL(`https://${url}`).searchParams.get('type')!] }))
const Data = await import('@/assets/data')
const { default: Panel } = await import('@/web/woke/disenchant/DisenchantPanel.vue')
const { default: Chip } = await import('@/web/woke/disenchant/DustFilterChip.vue')
const { dustUniques } = await import('@/web/woke/disenchant/data')
const { rankValue } = await import('@/web/woke/disenchant/calc')
const { chipValue } = await import('@/web/woke/disenchant/filter-chips')
const { listingCounts } = await import('@/web/woke/disenchant/listings')
const { tradeLink } = await import('@/web/woke/disenchant/widget')
const { splitJsonBlob } = await import('@/web/background/price-blob')
const { parseDenseChunks, findDivinePrice } = await import('@/web/woke/market/parse')

it('writes the dust', async () => {
  Data.useGameData('poe1')
  await loadGameData()
  const r = random(91)
  const known = dustUniques()
  const lines: unknown[] = []
  const odd = ["Kalandra's Touch", 'Skin of the Lords', "Night's Hold", "Rigwald's Curse", "Voll's Protector", 'Replica Tabula Rasa', 'Blackflame', "Kaom's Heart", 'Tabula Rasa', "Ventor's Gamble", 'Headhunter', 'Mageblood']
  for (let n = 0; n < 60; n++) {
    const names = [...new Set([...odd.filter(() => r.rnd() < 0.8), ...Array.from({ length: n % 15 === 14 ? 0 : 90 }, () => r.one(known).name), ...(r.rnd() < 0.7 ? ['The Newest Unique', "Hellbringer"] : [])])]
    const price = () => r.one([0.2, 0.7, 1, 1, 2, 5, 12, 90, 800]) * (r.rnd() < 0.3 ? 1 : 0.5 + r.rnd())
    const graph = () => r.one([[1, 2, 3, 4, 5, 6, 7], [1, 2, 3, 4, 5, 6, 7], [null, 1, null, 2, null, 0, 1], [null, null, 1, 2, 0, 1, 1], []])
    const row = (name: string, variant: string) => ({ name, ...(variant ? { variant } : {}), chaos: price(), ...(r.rnd() < 0.95 ? { graph: graph() } : {}) })
    const uniques = names.flatMap(name => r.one([[''], [''], ['', '5L', '6L'], ['6L'], ['Relic', ''], ['Wrath, 6L', 'Wrath']]).map(v => row(r.rnd() < 0.05 ? `Foulborn ${name}` : name, v)))
    const divine = r.one([150.4, 20])
    const text = JSON.stringify({ live: true, overviews: [
      { type: 'Currency', lines: [{ name: 'Divine Orb', chaos: divine, graph: [1, 2, 3, 4, 5, 6, 7] }, ...(r.rnd() < 0.85 ? [{ name: 'Turbulent Catalyst', chaos: r.one([0.05, 0.5, 2]) }, { name: 'Abrasive Catalyst', chaos: r.one([0.04, 0.8]) }] : []), { name: 'Tainted Catalyst', chaos: 0.01 }] },
      ...['UniqueWeapon', 'UniqueArmour', 'UniqueAccessory', 'UniqueJewel'].map((type, i) => ({ type, lines: uniques.filter((_, k) => k % 4 === i || (i === 1 && k % 11 === 0)) }))
    ] })
    const items = parseDenseChunks(splitJsonBlob(text) as any)
    snap = { league: 'L', ts: 1_796_000_000_000, divine: findDivinePrice(items), items }
    pages = Object.fromEntries(['UniqueWeapon', 'UniqueArmour', 'UniqueAccessory'].map(type => [type, { lines: uniques.slice(0, 40).filter(() => r.rnd() < 0.5).map(u => ({ name: r.rnd() < 0.1 ? `Foulborn ${u.name}` : u.name, detailsId: r.one(['a', 'b-6l', 'c-relic', 'd']), ...(r.rnd() < 0.95 ? { listingCount: r.upto(30) } : {}) })) }]))
    const typed = r.one(['', '', '', 'ring', "KAOM'S", ' the ', 'nothing at all'])
    const tool: any = {
      wmId: 1, wmType: 'woke-disenchant', wmTitle: 'Disenchant', wmFlags: [], wmWants: 'show', anchor: {}, mode: r.one(['per-chaos', 'total-cost', 'per-slot', 'per-gold', 'odd']),
      ...(r.rnd() < 0.8 ? { goldChaosPer10k: r.one([5, 0, 0.5, 40]) } : {}), minDust: r.one([0, 0, 5000, 250000]), maxGold: r.one([null, null, 9000]), maxChaos: r.one([null, null, 10]), hideThin: r.rnd() < 0.4, tradeIlvl: r.one([84, 82, undefined]),
      bought: r.rnd() < 0.5 ? { L: names.slice(0, 3), Old: ['X'] } : {}
    }
    listingCounts.value = null
    league.value = `X${n}`
    const m = mountSetup(Panel, { config: reactive(JSON.parse(JSON.stringify(tool))) }, { wm: { active: ref(true), show () {}, hide () {}, size: ref({ width: 1920, height: 1080 }) } })
    league.value = 'L'
    revision.value++
    await settle(3)
    const s = m.state
    s.text = typed
    const first = s.countsTitle
    s.countListings()
    await settle(3)
    const chip = (value: any, kind: any, always = false) => { const c = mountSetup(Chip, { value, kind, icon: '', sign: '', label: '', always }); const t = c.state.text; c.unmount(); return t }
    lines.push({
      text, pages, tool, typed, ranked: s.ranked.map((x: any) => [x.name, x.base, x.chaos, x.dust, x.quality, x.catalyse, x.cost, x.gold, x.slots, x.thin, rankValue(x, s.rankOpts)]),
      label: [s.modeLabel, s.modeTitle], title: s.countTitle, bought: [...s.boughtSet], first, then: s.countsTitle, counts: Object.fromEntries([...s.counts.counts].sort()), empty: !s.uniques.length,
      chips: [chip(tool.minDust, 'floor'), chip(tool.maxChaos, 'limit'), chip(tool.maxGold, 'limit'), chip(tool.goldChaosPer10k ?? 5, 'floor', true)], link: s.ranked.length ? tradeLink('L', s.ranked[0], tool.tradeIlvl || 84, 'www.pathofexile.com') : null
    })
    m.unmount()
  }
  save('dust-poe1', lines)
  save('dust-typed', ['', ' 48,200 ', '0', '-5', 'x', '1e3', '12.345', '1 000', ',', 'Infinity', '.5'].map(t => [t, chipValue('floor', t), chipValue('limit', t)]))
})
