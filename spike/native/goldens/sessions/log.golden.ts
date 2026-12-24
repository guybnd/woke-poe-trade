// Each log through today's session, map and death readers, and what is kept of it.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { vi } from 'vitest'
import { AREAS_JSON, FIX, madeLog, random } from './made'

vi.mock('@/web/Config', () => ({ beforeQuitSave: new Set(), AppConfig: () => ({}) }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async () => ({ deaths: [], runs: [] }) }))

import * as Data from '@/assets/data'
import { Poe2Areas } from '@/assets/data/poe2/areas'
import { poe2AreaRules } from '@/web/woke/poe2/area-rules'
import { poe2LogEvent } from '@/web/woke/poe2/client-log'
import { useAreaRules } from '@/web/woke/shared/area-rules'
import { useLogReader } from '@/web/woke/campaign/log-parse'
import { lineTime } from '@/web/woke/campaign/log-tail'
import { setAreaSkip } from '@/web/woke/shared/map-areas'
import { isSkippedArea, knownAreaName, setSkipAreas } from '@/web/woke/shared/skip-areas'
import { MapLog, keepMap, usualMapMs } from '@/web/woke/session-story/map-log'
import { usualFor } from '@/web/woke/session-story/usual'
import { NightTracker, hasPlay, keepNight, summarize } from '@/web/woke/session-story/story'
import { DeathTracker, deathGroup, matchCheck, runFromCheck } from '@/web/woke/death-recap/death-log'
import { matchWaystone, poe2AreaRules as deathRules } from '@/web/woke/death-recap/poe2/rules'

process.env.TZ = 'Australia/Melbourne'
const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v))

it('writes the log golden', () => {
  const areas = new Poe2Areas(JSON.parse(fs.readFileSync(AREAS_JSON, 'utf-8')))
  const out: string[] = []
  for (const poe2 of [false, true]) {
    Data.useGameData(poe2 ? 'poe2' : 'poe1')
    useLogReader(poe2 ? poe2LogEvent : null)
    useAreaRules(poe2 ? poe2AreaRules(areas) : null)
    setAreaSkip((id) => isSkippedArea(knownAreaName(id)))
    const real = (poe2 ? ['poe2-lines', 'poe2-real-nights'] : ['mapping-session', 'campaign-act1', 'trade-hideout', 'lab-merciless'])
      .map(n => fs.readFileSync(path.join(FIX, `${n}.txt`), 'utf-8').split(/\r?\n/).filter(l => l && !l.startsWith('#')))
    const r = random(poe2 ? 7 : 3)
    const logs = [...real, ...Array.from({ length: 130 }, () => madeLog(r, poe2, 8 + r.upto(60)))]
    for (const lines of logs) {
      const skip = r.rnd() < 0.25 ? r.one([['Strand', "Zealot's Vault"], [], ['Riverhold']]) : undefined
      setSkipAreas(skip)
      const drafts: any[] = []
      const reader = () => new NightTracker(d => { drafts.push(copy({ draft: d, night: summarize(d) })); maps.finish(d.lastAt) })
      let nights = reader()
      const runs: any[] = []
      const maps = new MapLog(m => { runs.push(copy(m)) })
      const events: any[] = []
      const deaths = new DeathTracker({ onMap: m => { events.push({ map: copy(m) }) }, onDeath: d => { events.push({ death: copy(d) }) } }, poe2 ? deathRules(areas) : undefined)
      // Somewhere the app is closed and opened again, going on from what it saved.
      const cut = r.rnd() < 0.5 ? r.upto(lines.length) : -1
      lines.forEach((l, i) => {
        if (i === cut) { const saved = copy(nights.draft); nights = reader(); nights.draft = saved }
        const at = lineTime(l) ?? 1_790_000_000_000
        deaths.feed(l, at)
        nights.feed(l, at)
        maps.feed(l, at)
      })
      const open = copy(nights.draft)
      const live = open && hasPlay(nights.draft!) ? copy(summarize(nights.draft!)) : null
      const current = copy(maps.current)
      maps.finish(nights.draft?.lastAt ?? 0)
      const kept = runs.reduce((l: any[], m) => keepMap(l, m), [])
      const checks = Array.from({ length: 6 }, (_, i) => ({ at: 0, name: r.one(['Strand Map', 'Map', 'Dunes Map', 'Blighted Strand Map', '']), tier: r.one([undefined, 1, 5, 10, 15, 16, 17]), mods: [{ matcher: String(i) }], unknown: [] as string[] }))
      const matched = events.filter(e => e.map).slice(0, 25).map(e => {
        const near = checks.map(c => ({ ...c, at: e.map.at - r.upto(50) * 60_000 }))
        const m = poe2 ? matchWaystone(near, e.map) : matchCheck(near, e.map)
        return { map: e.map, checks: near, run: m ? runFromCheck(e.map.key, e.map, m) : null }
      })
      out.push(JSON.stringify({
        poe2, skip, lines, cut, drafts, open, live, current, runs, kept, events, matched, groups: events.filter(e => e.death).map(e => deathGroup(e.death)),
        nights: drafts.map(d => d.night).reduce((l: any[], n) => keepNight(l, n), []),
        usual: usualMapMs(kept), usualFor: kept.map((m: any) => usualFor(m, kept))
      }))
    }
  }
  fs.writeFileSync(path.join(__dirname, 'log.ndjson.gz'), gzipSync(out.join('\n') + '\n', { level: 9 }))
})
