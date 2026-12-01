// Ctrl+Space in PoE 2: waystone and precursor tablet mods, as deep as PoE 1's
// map mod answers (search/lookups/map-bonus.ts).
//   "waystone mods more rarity"   mods by what they add, best first
//   "fire waystone mod"           a mod's rolls, what it adds, your rating
//   "breach tablet mods"          every mod a Breach Tablet can roll
//   "collector's"                 a tablet mod by its name
//   "desecrated waystone mods"    the Abyss mods
//   "dangerous waystone mods"     the build-weakness presets, with your ratings
//   "remnant mods", "sagas"       Expedition (expedition-search.ts)
// Fed through search/poe2/registry.ts (its own chunk, PoE 2 only).
import { AppConfig } from '@/web/Config'
import { matchRank } from '../../search/search'
import type { Lookup, LookupAction, LookupCard, LookupContext, LookupSection } from '../../search/lookups/types'
import type { Poe2SearchProvider } from '../../search/poe2/registry'
import { RATE_TITLE } from '../rules'
import type { ModRating } from '../rules'
import type { MapModsWidget } from '../widget'
import { loadWaystoneData, poe2State, waystoneData } from './state'
import { expeditionData, loadExpeditionData } from './expedition'
import type { ExpeditionData } from './expedition'
import { expeditionLookup } from './expedition-search'
import { REWARD_WORD, WAYSTONE_PRESETS, familyKey, rollText, waystonePresetRating } from './waystone-rules'
import type { RewardKey, TabletMod, WaystoneData, WaystoneFamily } from './waystone-rules'
import { POE2_PLAN_GOALS, plannerState, poe2PlanProblem, poe2PlanRows, poe2PlanStashSearch, poe2RatedAvoid, poe2Ticks } from './planner'
import type { Poe2PlanGoal } from './planner'

const MAP_MODS_TYPE = 'woke-map-mods'
const WAYSTONE_SOURCE = 'https://poe2db.tw/us/Waystones#WaystonesMods'
const MAX_ROWS = 24
const MAX_CARDS = 3

const REWARD_QUERY: Array<[RegExp, RewardKey]> = [
  [/monsters? rarity|magic|rares?/, 'magicRare'],
  [/rarity/, 'rarity'],
  [/pack/, 'pack'],
  [/waystones?|maps?/, 'waystones'],
  [/effectiveness|harder/, 'effect']
]
const WAYSTONE_WORDS = /\bwaystones?\b|\bmaps?\b/
const MOD_WORDS = /\bmods?\b|\bmodifiers?\b/
const TABLET_WORDS = /\b(?:precursor )?tablets?\b/

function actions (ctx: LookupContext, source: string): LookupAction[] {
  const out: LookupAction[] = []
  if (ctx.tools.has(MAP_MODS_TYPE)) out.push({ label: 'Open Map mods', tool: MAP_MODS_TYPE })
  out.push({ label: 'Source: poe2db', url: source })
  return out
}

function savedPlan () {
  try {
    const w = AppConfig().widgets.find(w => w.wmType === MAP_MODS_TYPE) as MapModsWidget | undefined
    return plannerState(w?.poe2?.planner)
  } catch { return plannerState(undefined) }
}

// "waystone planner", "waystone plan rarity": the Planner's mods for a reward,
// ticked as your Planner has them, with its stash search to copy.
function planCard (data: WaystoneData, goal: Poe2PlanGoal | null, ctx: LookupContext): LookupCard | null {
  const saved = savedPlan()
  const plan = goal ? { ...saved, goal } : saved
  const rated = ratings('waystone')
  const rows = poe2PlanRows(data.waystone, plan.goal)
  if (!rows.length) return null
  const universe = data.waystone.map(f => f.lines.join('\n'))
  const avoid = poe2RatedAvoid(data.waystone, rows, rated)
  const { ticked, searchRows } = poe2Ticks(rows, plan, rated, universe, avoid)
  const problem = poe2PlanProblem(searchRows, ticked, plan)
  const search = poe2PlanStashSearch(searchRows, ticked, plan, universe, avoid)
  const out: LookupAction[] = []
  if (search.text && !search.tooLong) out.push({ label: 'Copy stash search', copy: search.text })
  out.push(...actions(ctx, WAYSTONE_SOURCE))
  return {
    id: `poe2-waystone-plan:${plan.goal}`,
    group: 'Atlas',
    name: `Waystone planner: ${REWARD_WORD[plan.goal]}`,
    sub: `At least ${plan.need} of ${ticked.size} ticked mods${problem ? ` · ${problem}` : ''}`,
    icon: 'fas fa-map',
    sections: [{
      table: {
        head: ['Mod', `More ${REWARD_WORD[plan.goal]}`, 'Ticked'],
        rows: rows.slice(0, MAX_ROWS).map(r => ({ cells: [{ text: r.mod.lines.join(', '), sub: r.prefix ? 'Prefix' : 'Suffix' }, `+${r.value}%`, ticked.has(r.key) ? 'yes' : 'no'] }))
      }
    }, { text: [search.text ? `Stash search: ${search.text}` : search.problem ?? 'Too long for the stash box: use the trade search in Map mods, Planner tab.'] }],
    actions: out
  }
}

function ratings (tab: 'waystone' | 'tablet'): Record<string, ModRating> {
  try {
    const w = AppConfig().widgets.find(w => w.wmType === MAP_MODS_TYPE) as MapModsWidget | undefined
    if (!w || !w.poe2) return {}
    return poe2State(w)[tab].ratings
  } catch { return {} }
}

// "dangerous waystone mods", "waystone presets": the build weaknesses Map mods
// rates together (WAYSTONE_PRESETS), each with your rating and its mods.
const DANGER_WORDS = /\bdanger(?:ous)?\b|\bpresets?\b|\bweaknesses\b|\bdeadly\b|\bbad\b|\bavoid\b/
const RATE_SHORT: Record<ModRating, string> = { deadly: 'Bad', warn: 'Care', good: 'Want', ok: 'Not rated' }
export function presetsCard (ctx: LookupContext, rated: Record<string, ModRating>): LookupCard {
  const list = WAYSTONE_PRESETS.map(p => ({ p, r: waystonePresetRating(rated, p) }))
  const used = list.filter(x => x.r !== 'ok').length
  return {
    id: 'poe2-waystone:presets',
    group: 'Atlas',
    name: 'Dangerous waystone mods',
    sub: `${WAYSTONE_PRESETS.length} build weaknesses${used ? ` · ${used} rated` : ''}`,
    icon: 'fas fa-skull-crossbones',
    sections: [
      { rows: list.map(({ p, r }) => ({ label: p.label, value: RATE_SHORT[r], dim: r === 'ok', note: p.why })) },
      ...list.map(({ p }) => ({ label: p.label, text: p.keys })),
      { text: ['Rate a whole group at once from the Presets row in Map mods, Waystones tab: Care, then Bad.'] }
    ],
    actions: actions(ctx, WAYSTONE_SOURCE)
  }
}

const rewardText = (f: WaystoneFamily) => (Object.entries(f.rewards) as Array<[RewardKey, number]>)
  .map(([k, v]) => `${v}% more ${REWARD_WORD[k]}`).join(', ')

function waystoneSection (f: WaystoneFamily, rated: Record<string, ModRating>): LookupSection {
  const r = rated[familyKey(f)]
  return {
    label: `${f.source === 'desecrated' ? 'Desecrated ' : ''}${f.kind === 'P' ? 'Prefix' : 'Suffix'}`,
    text: [
      ...f.lines,
      ...(f.tiers?.length ? [`Rolls ${f.tiers.map(rollText).join(', ')}`] : []),
      ...(rewardText(f) ? [`Adds ${rewardText(f)}`] : []),
      r ? `Your rating: ${RATE_TITLE[r]}` : 'Not rated yet: rate it in Map mods, Waystones tab'
    ]
  }
}

function tabletSection (m: TabletMod, rated: Record<string, ModRating>): LookupSection {
  const r = rated[familyKey(m)]
  return {
    label: [m.name, m.kind === 'P' ? 'Prefix' : 'Suffix'].filter(Boolean).join(' · '),
    text: [
      ...m.lines,
      ...(m.rolls.length ? [`Rolls ${rollText(m.rolls)}`] : []),
      m.tablets ? `${m.tablets.join(', ')} Tablet only` : 'Every tablet type',
      r ? `Your rating: ${RATE_TITLE[r]}` : 'Not rated yet: rate it in Map mods, Tablets tab'
    ]
  }
}

function rewardCard (data: WaystoneData, key: RewardKey, ctx: LookupContext): LookupCard | null {
  const mods = data.waystone.filter(f => (f.rewards[key] ?? 0) > 0)
    .sort((a, b) => b.rewards[key]! - a.rewards[key]! || familyKey(a).localeCompare(familyKey(b)))
  if (!mods.length) return null
  const rated = ratings('waystone')
  return {
    id: `poe2-waystone-reward:${key}`,
    group: 'Atlas',
    name: `Waystone mods with more ${REWARD_WORD[key]}`,
    sub: `${mods.length} mods, best +${mods[0].rewards[key]}%`,
    icon: 'fas fa-map',
    sections: [{
      table: {
        head: ['Mod', `More ${REWARD_WORD[key]}`, 'Yours'],
        rows: mods.slice(0, MAX_ROWS).map(f => ({
          cells: [{ text: f.lines.join(', '), sub: rewardText(f) }, `+${f.rewards[key]}%`, rated[familyKey(f)] ? RATE_TITLE[rated[familyKey(f)]].split(':')[0] : '–']
        }))
      }
    }, { text: ['In PoE 2 every waystone mod adds its reward on top of its danger: Bad mods you skip cost you these.'] }],
    actions: actions(ctx, WAYSTONE_SOURCE)
  }
}

function waystoneCard (id: string, title: string, mods: WaystoneFamily[], ctx: LookupContext): LookupCard {
  const rated = ratings('waystone')
  return {
    id,
    group: 'Atlas',
    name: title,
    sub: mods.length === 1 ? (rewardText(mods[0]) || mods[0].lines[0]) : `${mods.length} mods`,
    icon: 'fas fa-map',
    sections: mods.slice(0, MAX_ROWS).map(f => waystoneSection(f, rated)),
    actions: actions(ctx, WAYSTONE_SOURCE)
  }
}

function tabletCard (id: string, title: string, mods: TabletMod[], ctx: LookupContext, type?: string): LookupCard {
  const rated = ratings('tablet')
  return {
    id,
    group: 'Atlas',
    name: title,
    sub: mods.length === 1 ? mods[0].lines[0] : `${mods.length} mods`,
    icon: 'fas fa-map',
    sections: mods.slice(0, MAX_ROWS).map(m => tabletSection(m, rated)),
    actions: actions(ctx, `https://poe2db.tw/us/${type ?? 'Breach'}_Tablet`),
    ...(type ? { tip: { name: `${type} Tablet` } } : {})
  }
}

export function waystoneLookup (data: WaystoneData | null): Lookup {
  return (query, ctx) => {
    const q = query.trim().toLowerCase().replace(/\s+/g, ' ')
    if (q.length < 4 || !data) return []
    const types = [...new Set(data.tablet.flatMap(m => m.tablets ?? []))]
    // Tablets: "breach tablet mods", "tablet mods", "precursor tablet".
    if (TABLET_WORDS.test(q) && (MOD_WORDS.test(q) || /^(?:\w+ )?(?:precursor )?tablets?$/.test(q))) {
      const type = types.find(t => q.includes(t.toLowerCase()))
      const rest = q.replace(TABLET_WORDS, ' ').replace(MOD_WORDS, ' ').replace(type?.toLowerCase() ?? '\u0000', ' ').replace(/\s+/g, ' ').trim()
      let mods = data.tablet.filter(m => !type || m.tablets === null || m.tablets.includes(type))
      if (rest.length >= 3) mods = mods.filter(m => m.lines.some(l => l.toLowerCase().includes(rest)) || m.name.toLowerCase().includes(rest))
      if (!mods.length) return []
      // A type's own mods first.
      mods = [...mods].sort((a, b) => Number(a.tablets === null) - Number(b.tablets === null))
      return [tabletCard(`poe2-tablet:${type ?? 'all'}:${rest}`, type ? `${type} Tablet mods` : 'Precursor tablet mods', mods, ctx, type)]
    }
    const waystone = WAYSTONE_WORDS.test(q)
    const asked = MOD_WORDS.test(q)
    // "waystone planner", "waystone plan pack".
    if (waystone && /\bplan(?:ner)?\b/.test(q)) {
      const hit = REWARD_QUERY.find(([re, k]) => k !== 'effect' && re.test(q.replace(WAYSTONE_WORDS, ' ')))
      const goal = hit && (POE2_PLAN_GOALS as RewardKey[]).includes(hit[1]) ? hit[1] as Poe2PlanGoal : null
      const card = planCard(data, goal, ctx)
      return card ? [card] : []
    }
    // "waystone mods more rarity", "more pack size waystone mods".
    if (waystone && asked && /\bmore\b|\bbest\b|\bfor\b/.test(q)) {
      const hit = REWARD_QUERY.find(([re]) => re.test(q.replace(WAYSTONE_WORDS, ' ')))
      if (hit) {
        const card = rewardCard(data, hit[1], ctx)
        return card ? [card] : []
      }
    }
    if (waystone && DANGER_WORDS.test(q)) return [presetsCard(ctx, ratings('waystone'))]
    if (waystone && asked && /\bdesecrated\b|\babyss/.test(q)) {
      const mods = data.waystone.filter(f => f.source === 'desecrated')
      return [waystoneCard('poe2-waystone:desecrated', 'Desecrated waystone mods', mods, ctx)]
    }
    // A tablet mod by its own name ("Collector's", "of the Cartographer").
    const byName = data.tablet.filter(m => m.name && (m.name.toLowerCase() === q || (asked && matchRank(m.name, q.replace(MOD_WORDS, '').trim()) === 0)))
    const out: LookupCard[] = []
    if (byName.length) out.push(...byName.slice(0, MAX_CARDS).map(m => tabletCard(`poe2-tablet-name:${m.name}:${familyKey(m)}`, `Tablet mod: ${m.name}`, [m], ctx)))
    // By the mod's text: needs "waystone" or "mod" so plain searches stay clean.
    if (!waystone && !asked) return out
    const rest = q.replace(WAYSTONE_WORDS, ' ').replace(MOD_WORDS, ' ').replace(/\s+/g, ' ').trim()
    if (rest.length < 3) {
      if (waystone && asked) return [...out, waystoneCard('poe2-waystone:all', 'Waystone mods', data.waystone.filter(f => f.source === 'waystone'), ctx)]
      return out
    }
    const hits = data.waystone.filter(f => f.lines.some(l => l.toLowerCase().includes(rest)))
    if (hits.length) out.push(waystoneCard(`poe2-waystone:text:${rest}`, `Waystone mods with "${rest}"`, hits, ctx))
    return out
  }
}

// Ctrl+Space's PoE 2 registry (search/poe2/registry.ts). The lookup is rebuilt
// only when the mod list comes in, not per key.
let cached: { data: WaystoneData | null, exp: ExpeditionData | null, look: Lookup } | null = null
export const provider: Poe2SearchProvider = {
  id: 'waystone-mods',
  order: 60,
  lookup: (): Lookup => {
    loadWaystoneData()
    loadExpeditionData()
    const data = waystoneData.value
    const exp = expeditionData.value
    if (!cached || cached.data !== data || cached.exp !== exp) {
      const way = waystoneLookup(data)
      const expedition = expeditionLookup(exp)
      cached = { data, exp, look: (q, ctx) => [...way(q, ctx), ...expedition(q, ctx)] }
    }
    return cached.look
  }
}
