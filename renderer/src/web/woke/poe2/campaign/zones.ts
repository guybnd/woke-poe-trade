// Ctrl+Space in PoE 2: a card for each campaign zone (search/poe2/campaign.ts),
// with its act, level, waypoint, the guide's suggested levels and what the
// route does there. Plain functions, so they test without the palette.
import { matchRank } from '../../search/search'
import { DEFAULT_ROUTE_OPTIONS } from '../../campaign/route-parse'
import type { Part, RouteStep } from '../../campaign/route-parse'
import type { LookupCard } from '../../search/lookups/types'
import { POE2_CAMPAIGN, loadPoe2Campaign, poe2Recommend, poe2RouteLoaded } from '.'

export const ZONE_GROUP = 'Campaign zones'
const MAX_CARDS = 6
const MAX_STEPS = 8

const flat = (parts: Part[]) => parts.map(p => p.text).join('').replace(/\s+/g, ' ').trim()

// What the route does in the zone: the steps done while there, in order.
function stepsIn (steps: readonly RouteStep[], areaId: string): RouteStep[] {
  return steps.filter(s => s.areaBefore === areaId)
}

export function zoneCards (query: string): LookupCard[] {
  const q = query.trim()
  if (q.length < 3) return []
  // The route file loads on the first search; the cards follow it in.
  if (!poe2RouteLoaded.value) {
    loadPoe2Campaign().catch(e => { console.warn('[search] PoE 2 campaign route did not load', e) })
    return []
  }
  const data = POE2_CAMPAIGN.data
  const route = POE2_CAMPAIGN.route(DEFAULT_ROUTE_OPTIONS)
  const hits: Array<{ id: string, rank: number }> = []
  for (const [id, row] of Object.entries(data.areas)) {
    if (!row[1]) continue
    const rank = matchRank(row[0], q)
    if (rank >= 0) hits.push({ id, rank })
  }
  hits.sort((a, b) => a.rank - b.rank || data.areas[a.id][1] - data.areas[b.id][1])
  return hits.slice(0, MAX_CARDS).map(({ id }) => {
    const [name, act, level, town, waypoint] = data.areas[id]
    const rec = poe2Recommend(id)
    const where = POE2_CAMPAIGN.actLabel(act)
    const steps = stepsIn(route.steps, id)
    const rows = [
      { label: 'Area level', value: String(level) },
      ...(rec ? [{ label: 'Suggested character level', value: `${rec[0]}–${rec[1]}` }] : []),
      { label: 'Waypoint', value: town ? 'Town' : waypoint ? 'Yes' : 'No' }
    ]
    const text = steps.slice(0, MAX_STEPS).flatMap(s => [flat(s.parts), ...s.subs.map(sub => `  ${flat(sub)}`)])
    return {
      id: `poe2-zone:${id}`,
      group: ZONE_GROUP,
      name,
      sub: `${where} · level ${level}${town ? ' · town' : ''}`,
      icon: town ? 'fas fa-campground' : 'fas fa-route',
      sections: [
        { rows },
        ...(text.length ? [{ label: 'On the route', text }] : [])
      ],
      actions: [{ label: 'Open Campaign', tool: 'woke-campaign' }]
    }
  })
}
