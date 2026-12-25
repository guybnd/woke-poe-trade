import * as Data from '@/assets/data'
import { checkPoe2Item, poe2Headline } from '@/web/woke/map-mods/poe2/check'
import { defaultPoe2State } from '@/web/woke/map-mods/poe2/state'
import { familyKey } from '@/web/woke/map-mods/poe2/waystone-rules'
import { TABLET_MIN_TOKEN, waystoneSearch } from '@/web/woke/map-mods/poe2/waystone-regex'
import { tabletTip, waystoneTip } from '@/web/woke/map-mods/poe2/mod-tips'
import { POE2_PLAN_GOALS, plannerState, poe2PlanProblem, poe2PlanRows, poe2PlanStashSearch, poe2PlanTradeQuery, poe2RatedAvoid, poe2Ticks, statLookups } from '@/web/woke/map-mods/poe2/planner'
import { JUICE_GOALS, juiceMods, modName, tabletLine, waystoneLine } from '@/web/woke/search/poe2/juice-plan'
import { afflictionDanger, chaosDanger, chaosFamilies, topTier, uniqueAfflictions } from '@/web/woke/search/poe2/trials-guide'
import { fixture, fixtureFiles, loadGameData } from '../../../../renderer/test/helpers/game-data'
import { entries, json, picks, rated, save } from './shared'

vi.mock('@/web/background/IPC', async () => (await import('../price/mocks')).ipc)
vi.mock('@/web/Config', async () => (await import('../price/mocks')).config)
vi.mock('@/web/woke/ui', async () => (await import('../price/mocks')).ui)

it('writes the PoE 2 Map mods goldens', async () => {
  Data.useGameData('poe2')
  await loadGameData()
  const out: unknown[] = []
  const data = json('poe2/waystone-mods.json')
  const { next, some } = picks(11)
  const first = (m: string) => m.split('\n')[0]
  const search = (tab: 'waystone' | 'tablet', ratings: Record<string, any>, highlight: any, autoTrim: boolean, mins: any) => {
    const mods = data[tab]
    const full = Object.fromEntries(Object.entries(ratings).map(([k, r]) => [mods.find((m: any) => familyKey(m) === k)?.lines.join('\n') ?? k, r]))
    const s = waystoneSearch({ ratings: full, universe: mods.map((m: any) => m.lines.join('\n')), names: tab === 'waystone' ? undefined : mods.map((m: any) => m.name), highlight, autoTrim, mins: tab === 'waystone' ? mins : undefined, minToken: tab === 'waystone' ? undefined : TABLET_MIN_TOKEN })
    out.push({ tab, ratings, highlight, autoTrim, mins, search: { text: s.text, length: s.length, tooLong: s.tooLong, missing: s.missing.map(first), tokens: Object.fromEntries(Object.entries(s.tokens).map(([m, t]) => [first(m), t])), dropped: s.dropped.map(first) } })
  }
  for (const tab of ['waystone', 'tablet'] as const) {
    const keys: string[] = [...new Set<string>(data[tab].map(familyKey))]
    search(tab, defaultPoe2State()[tab].ratings, 'good', true, {})
    for (let i = 0; i < 30; i++) {
      const mins = Object.fromEntries(some(['rarity', 'pack', 'waystones', 'revives'], Math.floor(next() * 4)).map(m => [m, m === 'revives' ? 2 : 1 + Math.floor(next() * 1200)]))
      search(tab, rated(some(keys, 1 + Math.floor(next() * 20)), next, ['deadly', 'deadly', 'warn', 'good']), next() < 0.3 ? 'bad' : 'good', next() < 0.6, mins)
    }
    for (let i = 0; i < keys.length; i += 30) search(tab, Object.fromEntries(keys.slice(i, i + 30).map(k => [k, 'deadly'])), 'good', false, {})
  }
  out.push({ tips: { waystone: data.waystone.map((m: any) => { const t = waystoneTip(m); return [t.head, t.text, t.notes!.filter(Boolean)] }), tablet: data.tablet.map((m: any) => { const t = tabletTip(m); return [t.head, t.text, t.notes!.filter(Boolean)] }) } })

  const statOf = (mod: any): string | null => {
    for (const text of statLookups(mod)) {
      const ids = Data.STAT_BY_MATCH_STR(text)?.stat.trade?.ids
      const id = (mod.source === 'desecrated' ? ids?.desecrated?.[0] : null) ?? ids?.explicit?.[0]
      if (id) return id
    }
    return null
  }
  out.push({ trade: data.waystone.map(statOf) })
  const universe = data.waystone.map((f: any) => f.lines.join('\n'))
  for (let i = 0; i < 40; i++) {
    const goal = POE2_PLAN_GOALS[i % 4]
    const names = poe2PlanRows(data.waystone, goal).map(r => r.key)
    const saved: any = i < 4 ? { goal } : i === 4 ? undefined : { goal, on: some(names, Math.floor(next() * 3)), off: some(names, Math.floor(next() * 6)), need: Math.floor(next() * 5), pre: Math.floor(next() * 3), suf: Math.floor(next() * 3), total: next() < 0.5 ? 0 : Math.floor(next() * 300), tier: Math.floor(next() * 17) }
    const ratings = i % 2 ? rated(some(data.waystone.map(familyKey), 8), next, ['deadly', 'good']) : {}
    const plan = plannerState(saved)
    const rows = poe2PlanRows(data.waystone, plan.goal)
    const avoid = poe2RatedAvoid(data.waystone, rows, ratings)
    const t = poe2Ticks(rows, plan, ratings, universe, avoid)
    const s = poe2PlanStashSearch(t.searchRows, t.ticked, plan, universe, avoid)
    out.push({ plan: saved ?? {}, ratings, goal: plan.goal, rows: rows.map(r => [r.key, r.value, r.prefix, r.desecrated]), ticked: rows.filter(r => t.ticked.has(r.key)).map(r => r.key), left: rows.filter(r => t.left.has(r.key)).map(r => r.key), problem: poe2PlanProblem(t.searchRows, t.ticked, plan), search: [s.text, s.tooLong, s.problem ?? null, s.minToken], query: poe2PlanTradeQuery(t.searchRows, t.ticked, plan, statOf, avoid) })
  }

  for (const g of JUICE_GOALS) {
    const m = juiceMods(g, data)
    out.push({ juice: g.id, label: g.label, words: g.words, tablet: m.tablet.map(t => [modName(t), tabletLine(t)]), waystone: m.waystone.map(waystoneLine) })
  }
  const trials = json('poe2/trials.json')
  out.push({ chaos: chaosFamilies(trials.chaos).map(f => [f.family, f.tiers.map(t => [t.tier, chaosDanger(t, topTier(f))])]), afflictions: uniqueAfflictions(trials.afflictions).map(a => [a.name, afflictionDanger(a)]) })

  for (const f of fixtureFiles('poe2', '.txt')) {
    const text = fixture(`poe2/${f}`)
    const state = defaultPoe2State()
    const lines = checkPoe2Item(text, data, state)?.mods ?? []
    lines.forEach((m, i) => { if (m.mod) (f.includes('tablet') ? state.tablet : state.waystone).ratings[familyKey(m.mod)] = (['good', 'deadly', 'warn', 'good'] as const)[i % 4] })
    state.waystone.mins = { rarity: 30, waystones: 100, revives: 2 }
    const r = checkPoe2Item(text, data, state)
    if (!r) continue
    out.push({ card: f, text, set: state, name: r.name, base: r.base, uses: r.uses, verdict: r.verdict, headline: poe2Headline(r), mods: r.mods.map(m => [m.line, m.mod ? familyKey(m.mod) : null, m.rating]), mins: r.mins.map(m => [m.key, m.need, m.value, m.met]) })
  }
  out.push(...entries([]))
  save('poe2', out)
})
