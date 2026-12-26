// Shared by both games. crates/dock/data/<game>.json ships with the native
// app: arenas, areas, What's new, and each icon's
// picture. cases-<game>.json holds today's answers for the Rust tests.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { activeGame, hideForGame } from '@/web/woke/game'
import { BOSS_ARENAS, BOSS_AREAS } from '@/web/woke/shared/boss-areas'
import { zoneKind } from '@/web/woke/shared/zone'
import { parseLogLine, useLogReader } from '@/web/woke/campaign/log-parse'
import { useAreaRules } from '@/web/woke/shared/area-rules'
import { poe2AreaRules } from '@/web/woke/poe2/area-rules'
import { poe2LogEvent } from '@/web/woke/poe2/client-log'
import { loadPoe2Areas } from '@/assets/data/poe2/areas'
import { NEWS, newsExpired, newsInGame, setNewsGame } from '@/web/woke/tab-bar/news'
import '@/web/woke/tab-bar/news-files'
import { groupNews } from '@/web/woke/tab-bar/news-groups'
import { hasShowMe, NEWS_DEMOS, SHOW_ME_NEEDS } from '@/web/woke/tab-bar/news-demos'
import { NEWS_SPOTS } from '@/web/woke/tab-bar/goto-targets'
import { WORTH } from '@/web/woke/tab-bar/worth-knowing'
import { artFor, iconFor } from '@/web/woke/tab-bar/tools'
import { DOCK_ORDER, DOCK_NAMES, DOCK_LIST_NAMES } from '@/web/woke/dock/dock'
import { DOCK_ART_ITEMS, gameIcon, moduleIcon } from '@/web/woke/ui/game-icons'
import { MODULES } from '@/web/woke/modules'
import { parsePins } from '@/web/woke/pins/pins'

const root = path.resolve(__dirname, '../../../..')
const read = (rel: string) => fs.readFileSync(path.join(root, rel), 'utf-8')
const logs = (rel: string) => read(`testing/fixtures/client-logs/${rel}`).split(/\r?\n/).filter(Boolean)

export async function writeGoldens (game: 'poe1' | 'poe2') {
  const poe2 = game === 'poe2'
  activeGame.value = game
  hideForGame(game)
  setNewsGame(game)
  const areas = poe2 ? await loadPoe2Areas() : null
  if (poe2) {
    if (!areas) throw new Error('no PoE 2 areas')
    useAreaRules(poe2AreaRules(areas))
    useLogReader(poe2LogEvent)
  }
  // What Show me does: a sample check or search, or the part of a tab it's about.
  const how = (id: string) => ({ ...NEWS_DEMOS[id], ...(NEWS_SPOTS[id] ? { spot: NEWS_SPOTS[id] } : {}), needs: SHOW_ME_NEEDS[id] })
  const news = NEWS.filter(n => newsInGame(n)).map(n => ({ ...n, ...how(n.id), show: hasShowMe(n, !poe2) }))
  const worth = WORTH.map(n => ({ ...n, ...how(n.id), since: '', show: hasShowMe(n, !poe2) }))
  const data = {
    // The version these lines of news are counted from.
    version: JSON.parse(read('main/package.json')).version,
    arenas: { areas: BOSS_AREAS, names: BOSS_ARENAS },
    // Only what kind each area is.
    kinds: areas ? Object.fromEntries(Object.entries(areas.file.areas).map(([id, a]) => [id, a.kind])) : {},
    news,
    worth,
    // Each line's tool, as All tools draws it.
    toolIcons: Object.fromEntries([...new Set([...news, ...worth].map(n => n.wmType))].map(t => [t, { name: '', art: artFor(t) ?? null, fa: iconFor(t) }])),
    // Those a menu can turn off.
    modules: MODULES.filter(m => m.group !== 'apt').map(m => m.id),
    icons: Object.fromEntries(DOCK_ORDER.map(id => [id, {
      name: DOCK_NAMES[id] ?? DOCK_LIST_NAMES[id],
      ...(id === 'toolkit' ? { art: null, fa: 'fas fa-exclamation' }
        : id === 'whats-new' ? { art: gameIcon(DOCK_ART_ITEMS.whatsNew), fa: 'fas fa-gift' }
          // A module only while its reader is on.
          : id === 'net-worth' ? { art: artFor('woke-net-worth') ?? null, fa: 'fas fa-scale-balanced' }
          : id === 'trade-live' ? { ...moduleIcon('trade-searches'), fa: 'fas fa-bolt' } : moduleIcon(id))
    }]))
  }
  const [file, text] = [path.join(__dirname, `../../crates/dock/data/${game}.json`), JSON.stringify(data, null, 1) + '\n']
  // A release is being made: what the app has must be today's. Nothing is written.
  if (process.env.WOKE_CHECK) {
    if (fs.readFileSync(file, 'utf-8').replace(/\r\n/g, '\n') !== text) throw new Error(`crates/dock/data/${game}.json is out of date (What's new, areas or icons changed). Run this without WOKE_CHECK, then build the app again.`)
    return
  }
  fs.writeFileSync(file, text)

  const names = ['', 'Luxurious Hideout', 'Highgate', "Aspirants' Plaza", 'The Feared', ...Object.keys(BOSS_ARENAS)]
  const ids = [...new Set(['', '1_1_1', '1_1_town', '2_6_town', '1_11_town', '1_3_7', 'HideoutLuxurious', 'HeistHub', 'Menagerie_Hub', 'KalguuranSettlersLeague', 'Abyss_Hub', 'SanctumFoyer_Hub',
    'Labyrinth_Airlock', 'Labyrinth_boss_1', 'EndGame_Labyrinth_trials_spikes', 'MapWorldsStrand', 'MapWorldsJungleValley', 'Delve_Main', 'MapHideoutFelled_Claimable', 'MapUberBoss_Monolith', 'MapNewThing', 'Abyss_Depths1',
    ...Object.keys(BOSS_AREAS), ...Object.keys(areas?.file.areas ?? {})])]
  const zones = ids.flatMap(id => (id.length % 5 ? names.slice(0, 3) : names).map(n => [id, n, zoneKind(id, n)]))
  const lines = (poe2 ? ['poe2-lines.txt', 'poe2-real-nights.txt'] : ['campaign-act1.txt', 'lab-merciless.txt', 'mapping-session.txt', 'trade-hideout.txt']).flatMap(logs).slice(0, 4000)
  const cases = {
    zones,
    lines: lines.map(l => [l, parseLogLine(l)]),
    expired: ['1.330.45', '1.330.46', '1.330.47', '1.330.48', '1.330.49', '1.331.0', '1.331.1', '1.900.0', '1.900.1', '1.900.2', '0.0.0-test'].map(v => [v, news.filter(n => !newsExpired(n.since, v)).map(n => n.id)]),
    groups: groupNews(news as any).map(g => [g.key, g.name, g.topic ?? null, g.lines.map(n => n.id)]),
    pins: [null, 'nope', '{}', JSON.stringify([
      { id: 'a', kind: 'dock', title: 'A', opacity: 5, spots: { town: { x: 150, y: 10 }, field: { x: 'x' } }, data: { id: 'run-timer', n: 3 } },
      { id: 'a', kind: 'dock' }, { kind: 'dock' }, null,
      { id: 'dock:death-recap', kind: 'dock' }, { id: 'dock:session-story', kind: 'dock', opacity: '70' },
      { id: 'item-price:Divine Orb', kind: 'item-price', data: {} },
      { id: 'dock:pob-builds', kind: 'dock', title: 'PoB builds', icon: 'fas fa-map', data: { id: 'pob-builds' }, opacity: 60.4, spots: { town: { x: 3, y: 4 }, field: { x: 50, y: -60 } } }
    ])].map(raw => [raw, parsePins(raw)])
  }
  fs.writeFileSync(path.join(__dirname, `dock-${game}.json.gz`), gzipSync(JSON.stringify(cases), { level: 9 }))
}
