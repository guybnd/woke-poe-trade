// Your deaths in Ctrl+Space, PoE 2: "death" (or "died", "deaths") gives your
// last death, where, how long after entering, and the mods of the waystone
// you checked for that map. A Ctrl+Space provider (search/poe2/registry.ts).
import { fillRoll } from '../../map-mods/rules'
import { ANALYTICS_TYPE } from '../../analytics/types'
import { ordinal, shortTime, whenText } from '../death-log'
import type { DeathRecord, RunRecord } from '../death-log'
import { useDeathRecap } from '../store'
import type { Lookup, LookupCard, LookupRow } from '../../search/lookups/types'
import type { Poe2SearchProvider } from '../../search/poe2/registry'

export const DEATHS_GROUP = 'Deaths'
const WORDS = /^(?:deaths?|died|die|dying|death recap|where (?:did )?i die)$/i
const EARLIER = 4

function modRows (run: RunRecord | null): LookupRow[] {
  if (!run?.mods) return []
  return [
    ...run.mods.map(m => ({ label: fillRoll(m.matcher, m.roll) })),
    ...(run.unknown ?? []).map(text => ({ label: text, dim: true }))
  ]
}

export function deathCards (deaths: readonly DeathRecord[], runByKey: ReadonlyMap<string, RunRecord>, canOpen: boolean, now = Date.now()): LookupCard[] {
  const last = deaths[0]
  if (!last) return []
  const run = last.runKey ? runByKey.get(last.runKey) ?? null : null
  const mods = modRows(run)
  const where = last.runKey ? 'map' : 'area'
  const facts: LookupRow[] = [
    { label: 'Death', value: `${ordinal(last.nth)} in this ${where}` },
    { label: last.returned ? 'After coming back' : 'After entering', value: shortTime(last.sinceEnterMs) },
    { label: 'Character', value: last.character },
    ...(run?.tier ? [{ label: 'Waystone', value: `Tier ${run.tier}` }] : []),
    ...(last.voice ? [{ label: 'Last voice', value: `${last.voice.name}, ${shortTime(last.voice.msBefore)} before` }] : [])
  ]
  const earlier = deaths.slice(1, 1 + EARLIER).map(d => ({ label: d.name, value: `${ordinal(d.nth)} death`, note: whenText(d.at, now) }))
  return [{
    id: 'poe2-death-last',
    group: DEATHS_GROUP,
    name: `Last death: ${last.name}`,
    sub: whenText(last.at, now),
    icon: 'fas fa-skull',
    title: last.name,
    sections: [
      { rows: facts },
      ...(last.runKey
        ? [mods.length
            ? { label: `Waystone mods (likely: ${(run?.candidates ?? 1) > 1 ? `the last of ${run!.candidates} waystones of this tier` : 'the last waystone of this tier'} you checked)`, rows: mods }
            : { label: 'Waystone mods', text: ['Not known: price check a waystone before opening it to have its mods kept.'] }]
        : []),
      ...(earlier.length ? [{ label: 'Earlier deaths', rows: earlier }] : [])
    ],
    actions: canOpen ? [{ label: 'Open Sessions', open: { tool: ANALYTICS_TYPE, id: 'history' } }] : []
  }]
}

const lookup: Lookup = (query, ctx) => {
  if (!WORDS.test(query.trim())) return []
  // Sessions switched off: no deaths are read, so nothing to show.
  if (!ctx.tools.has(ANALYTICS_TYPE)) return []
  const store = useDeathRecap()
  store.load()
  return deathCards(store.deaths.value, store.runByKey.value, true, ctx.now)
}

export const provider: Poe2SearchProvider = { id: 'death-recap', order: 55, lookup: () => lookup }
