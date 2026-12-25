import { parseClipboard } from '@/parser'
import { checkMap, isMapLike } from '@/web/woke/map-mods/check'
import { initMapModsWidget } from '@/web/woke/map-mods/widget'
import { allMapNames, heistRowOf, modsForMode, tier17Mods } from '@/web/woke/map-mods/data'
import { STATS_ITERATOR } from '@/assets/data'
import { PRESETS, defaultProfile } from '@/web/woke/map-mods/rules'
import { profileRegex } from '@/web/woke/map-mods/search'
import { BONUS_LABEL, bonusTip, modsOfLine, rowBonus, sortValue, wantsFor } from '@/web/woke/map-mods/bonuses'
import { DEFAULT_PLANNER, PLAN_GOALS, isTicked, planProblem, planRows, planStashSearch, planTradeQuery, planUniverse, ratedAvoid } from '@/web/woke/map-mods/planner'
import { plannerGoalFor } from '@/web/woke/map-mods/goal'
import { fixture, fixtureFiles, loadGameData } from '../../../../renderer/test/helpers/game-data'
import { entries, json, picks, rated, save } from './shared'

vi.mock('@/web/background/IPC', async () => (await import('../price/mocks')).ipc)
vi.mock('@/web/Config', async () => (await import('../price/mocks')).config)
vi.mock('@/web/woke/ui', async () => (await import('../price/mocks')).ui)

it('writes the PoE 1 Map mods goldens', async () => {
  await loadGameData()
  const out: unknown[] = []
  const all = (mode: any) => modsForMode(mode, defaultProfile())
  out.push({ lists: { maps: all('maps'), heist: all('heist'), charts: all('charts'), t17: [...tier17Mods()].sort(), names: allMapNames().length } })

  // Searches: a fresh profile, every preset, and picks by the dozen in each tab.
  const { next, some } = picks(7)
  const search = (profile: any, mode: any) => { const { text, length, tooLong, missing, tokens, dropped } = profileRegex(profile, mode); out.push({ profile, mode, search: { text, length, tooLong, missing, tokens, dropped } }) }
  search(defaultProfile(), 'maps')
  search({ ...defaultProfile(), ratings: Object.fromEntries(PRESETS.flatMap(p => p.matchers.map(m => [m, 'deadly']))), autoTrim: true }, 'maps')
  for (const mode of ['maps', 'heist', 'charts']) {
    const mods = all(mode)
    for (let i = 0; i < 24; i++) {
      const list = rated(some(mods, 1 + Math.floor(next() * 24)), next, ['deadly', 'deadly', 'warn', 'good'])
      const [highlight, autoTrim] = [next() < 0.3 ? 'bad' : 'good', next() < 0.6]
      const profile: any = { ...defaultProfile(), ratings: {}, mins: {} }
      if (mode === 'maps') Object.assign(profile, { ratings: list, highlight, autoTrim, hideT17: next() < 0.5, minsAny: next() < 0.5, mins: Object.fromEntries(some(['quantity', 'rarity', 'packSize', 'quality', 'currency', 'scarabs', 'maps', 'divCards'], Math.floor(next() * 4)).map(m => [m, 1 + Math.floor(next() * 200)])) })
      else Object.assign(profile, { [mode === 'heist' ? 'heistRatings' : 'chartRatings']: list, ...(i % 3 ? { tabSearch: { [mode]: { highlight, autoTrim } } } : {}) })
      search(profile, mode)
    }
  }
  // Every mod's own text.
  for (const mode of ['maps', 'heist', 'charts']) {
    const mods = all(mode)
    for (let i = 0; i < mods.length; i += 40) search({ ...defaultProfile(), ratings: {}, [mode === 'maps' ? 'ratings' : mode === 'heist' ? 'heistRatings' : 'chartRatings']: Object.fromEntries(mods.slice(i, i + 40).map(m => [m, 'deadly'])) }, mode)
  }

  const bonuses = json('map-bonuses.json')
  for (const line of all('maps')) {
    for (const t17 of [true, false]) {
      const mods = modsOfLine(bonuses, line, t17)
      if (!mods.length) continue
      const keys = Object.keys(BONUS_LABEL) as any[]
      out.push({ line, t17, bonus: rowBonus(mods), sort: keys.map(k => [k, sortValue(mods, k), wantsFor(mods, k)]), tip: bonusTip(mods, bonuses.built) })
    }
  }

  const universe = planUniverse(bonuses)
  const lines = [...new Set(PLAN_GOALS.flatMap(g => planRows(bonuses, g).flatMap(r => r.wordings)))]
  for (let i = 0; i < 60; i++) {
    const farming = (['any', 'any', 'currency', 'atlas'] as const)[i % 4]
    const names = planRows(bonuses, PLAN_GOALS[i % 4]).map(r => r.key)
    const saved: any = i < 4 ? undefined : { goal: PLAN_GOALS[Math.floor(next() * 4)], goalPicked: next() < 0.7, on: some(names, Math.floor(next() * 3)), off: some(names, Math.floor(next() * 8)), need: Math.floor(next() * 5), pre: Math.floor(next() * 3), suf: Math.floor(next() * 3), total: next() < 0.5 ? 0 : Math.floor(next() * 300) }
    const ratings = i % 2 ? rated(some(lines, 6), next, ['deadly', 'good']) : {}
    const farm = plannerGoalFor(farming)
    const s = { ...DEFAULT_PLANNER, ...saved }
    const state = farm && !s.goalPicked ? { ...s, goal: farm } : s
    const rows = planRows(bonuses, state.goal)
    const ticked = new Set(rows.filter(r => isTicked(r, state, ratings)).map(r => r.key))
    const avoid = ratedAvoid(bonuses, rows, ratings)
    const search = planStashSearch(rows, ticked, state, universe, allMapNames(), avoid)
    out.push({ plan: saved ?? {}, farming, ratings, goal: state.goal, rows: rows.map(r => [r.key, r.value, r.prefix, r.matchers]), ticked: rows.filter(r => ticked.has(r.key)).map(r => r.key), problem: planProblem(rows, ticked, state), search: [search.text, search.tooLong, search.problem ?? null, search.minToken], trade: planTradeQuery(rows, ticked, state, avoid) })
  }

  for (const id of ['items', 'items-new-league'].flatMap(d => fixtureFiles(d, '.txt').map(f => `${d}/${f}`))) {
    const text = fixture(id)
    const res = parseClipboard(text)
    if (res.isErr() || !isMapLike(res.value)) continue
    const config: any = {}
    initMapModsWidget(config)
    config.profiles[0].mins = { quantity: 90, rarity: 40, quality: 10, maps: 5, packSize: 20 }
    config.profiles[0].minsAny = id.length % 2 === 0
    const r = checkMap(res.value, config)
    out.push({ card: id, text, any: config.profiles[0].minsAny, name: r.name, sub: r.sub, juice: r.juice?.label ?? null, goals: r.goals && r.goals.rows.map(g => [g.label, g.need, g.value, g.met]) })
  }

  const heist = [...new Set([...STATS_ITERATOR('AreaMods')].flatMap(s => s.matchers.map(m => m.string)).filter(m => heistRowOf(m)))]
  out.push(...entries(heist))
  save('poe1', out)
})
