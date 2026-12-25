// What today's Ctrl + Space search says of the campaign, for crates/campaign's
// offers: PoE 1's zones and gem sources, PoE 2's zones and run timer card.
// Writes gem-drops.json too: gem-drops.ts as data. Run the play goldens first.
import fs from 'fs'
import path from 'path'
import { gunzipSync, gzipSync } from 'zlib'
import { it } from 'vitest'
import { loadGameData } from '../../../../renderer/test/helpers/game-data'
import { gameItems } from '@/web/woke/search/game-items'
import { gemLookup, transfiguredBase } from '@/web/woke/search/lookups/gems'
import type { GemTable } from '@/web/woke/search/lookups/gems'
import { GEM_DROPS } from '@/web/woke/search/lookups/gem-drops'
import { rewardCounts, zoneFacts, zoneLookup } from '@/web/woke/search/lookups/zones'
import { routeData, routeSources } from '@/web/woke/campaign/route-data'
import raw from '@/web/woke/pob-builds/gem-sources.json'
import type { LookupContext } from '@/web/woke/search/lookups/types'
import { usePoe2Route } from '@/web/woke/poe2/campaign'
import { withZoneActs } from '@/web/woke/poe2/campaign/zone-list'
import { zoneCards } from '@/web/woke/poe2/campaign/zones'
import { matchesRunTimer, runTimerCard } from '@/web/woke/search/poe2/run-timer-card'
import { useRunRules } from '@/web/woke/campaign/run-timer'
import { POE2_RUN_RULES } from '@/web/woke/poe2/run-timer'

const ctx = {} as LookupContext
const write = (name: string, v: unknown) => { fs.writeFileSync(path.join(__dirname, name), gzipSync(JSON.stringify(v), { level: 9 })) }
const file = (rel: string) => JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../../../renderer/public/data', rel), 'utf8'))
// Whole names, their starts, their words, and some that are typed otherwise.
const ways = (names: string[]) => [...new Set(names.flatMap((n, i) => [n, n.slice(0, 3 + i % 6), n.split(' ').at(-1)!, i % 5 ? n.toLowerCase() : ` ${n.toUpperCase().replaceAll("'", '')}  `, n.split(' ').map(w => w.slice(0, 4)).join(' ')]))]

it('writes PoE 1', async () => {
  await loadGameData()
  const table = raw as unknown as GemTable
  const names = gameItems().filter(i => i.namespace === 'GEM').filter(i => table[i.refName] || (i.gem?.transfigured && transfiguredBase(i.refName, table))).map(i => i.refName)
  const zones = zoneFacts(routeSources, routeData)
  const [gem, zone] = [gemLookup(table, names), zoneLookup(zones, rewardCounts(table))]
  const cases = [...ways([...names, 'no such gem']).map(q => ['gems', q, gem(q, ctx)]), ...ways([...zones.map(z => z.name), 'the', 'the  coast', 'thecoast', 'lunaris temple']).map(q => ['zones', q, zone(q, ctx)])]
  write('search-poe1.json.gz', cases)
  fs.writeFileSync(path.resolve(__dirname, '../../crates/campaign/data/gem-drops.json'), JSON.stringify(GEM_DROPS, null, 1) + '\n')
})
it('writes PoE 2', () => {
  const route = withZoneActs(file('poe2/campaign-route.json'), file('poe2/areas.json').areas)
  usePoe2Route(route)
  const cases: unknown[] = ways([...Object.values(route.areas).map(a => a[0]), 'the', 'of']).map(q => ['campaign', q, zoneCards(q)])
  useRunRules(POE2_RUN_RULES)
  for (const q of ['r', 'run', 'RUN t', ' pb ', 'personal best', 'splits', 'sum of', 'rune', 'campaign', 'timers']) cases.push(['words', q, matchesRunTimer(q)])
  const plays = gunzipSync(fs.readFileSync(path.join(__dirname, 'poe2.ndjson.gz'))).toString().trim().split('\n').map(l => JSON.parse(l)).filter(l => l.kind === 'play')
  for (const { saved } of plays) {
    const at = (saved.timer.poe2?.lastLogAt ?? 0) + 95_000
    const st = saved.timer.poe2
    if (!st) continue
    for (const more of [{}, { run: null }, { skipTown: true, skipAfk: true }, { run: st.run && { ...st.run, runningSince: null } }, { history: [] }, { history: st.history.slice(1), compareTo: st.history.at(-1)?.id ?? null }]) {
      const w = { ...saved.timer, poe2: { ...st, ...more } }
      cases.push(['run-timer', { at, st: w.poe2 }, runTimerCard(w, at)])
    }
  }
  write('search-poe2.json.gz', cases)
})
