// Shared by both games. crates/dock/data/<game>.json ships with the native
// app: arenas, areas, bosses with their drops, What's new, and each icon's
// picture. cases-<game>.json holds today's answers for the Rust tests.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { activeGame, hideForGame } from '@/web/woke/game'
import { BOSS_ARENAS, BOSS_AREAS } from '@/web/woke/shared/boss-areas'
import { zoneKind, arenaBosses } from '@/web/woke/shared/zone'
import { parseLogLine, useLogReader } from '@/web/woke/campaign/log-parse'
import { useAreaRules } from '@/web/woke/shared/area-rules'
import { poe2AreaRules } from '@/web/woke/poe2/area-rules'
import { poe2LogEvent } from '@/web/woke/poe2/client-log'
import { loadPoe2Areas } from '@/assets/data/poe2/areas'
import { loadPoe2Uniques } from '@/assets/data/poe2/wiki'
import { BOSSES } from '@/web/woke/boss-runs/bosses'
import { ESTIMATED_RATES } from '@/web/woke/boss-runs/estimates'
import { bossesAtLevel, evaluateBoss, cardDrops, priceResolver } from '@/web/woke/boss-runs/calc'
import { emptyBossPrefs } from '@/web/woke/boss-runs/game-prefs'
import { POE2_PINNACLES, buildPoe2Bosses, poe2BossesHere } from '@/web/woke/boss-runs/poe2/bosses'
import { NEWS, newsExpired, newsInGame, setNewsGame } from '@/web/woke/tab-bar/news'
import '@/web/woke/tab-bar/news-files'
import { groupNews } from '@/web/woke/tab-bar/news-groups'
import { hasShowMe } from '@/web/woke/tab-bar/news-demos'
import { WORTH } from '@/web/woke/tab-bar/worth-knowing'
import { artFor, iconFor } from '@/web/woke/tab-bar/tools'
import { DOCK_ORDER, DOCK_NAMES, DOCK_LIST_NAMES } from '@/web/woke/dock/dock'
import { DOCK_ART_ITEMS, gameIcon, moduleIcon } from '@/web/woke/ui/game-icons'
import { visceraHere } from '@/web/woke/wickerman/viscera'
import { actFromAreaId } from '@/web/woke/campaign/log-parse'
import { MODULES } from '@/web/woke/modules'
import { VARIABLE_ITEMS } from '@/web/woke/shared/unid-prices'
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
  const bosses = poe2 ? buildPoe2Bosses((await loadPoe2Uniques())!) : BOSSES
  const news = NEWS.filter(n => newsInGame(n)).map(n => ({ ...n, show: hasShowMe(n, !poe2) }))
  const worth = WORTH.map(n => ({ ...n, since: '', show: hasShowMe(n, !poe2) }))
  const data = {
    // The version these lines of news are counted from.
    version: JSON.parse(read('main/package.json')).version,
    arenas: { areas: BOSS_AREAS, names: BOSS_ARENAS },
    // Only what kind each area is.
    kinds: areas ? Object.fromEntries(Object.entries(areas.file.areas).map(([id, a]) => [id, a.kind])) : {},
    bosses: bosses.map(b => ({
      id: b.id, name: b.name, tier: b.tier, entry: b.entry, entryUnknown: b.entryUnknown, drops: b.drops,
      estimates: b.estimates ?? ESTIMATED_RATES[b.id],
      areas: poe2 ? POE2_PINNACLES.find(s => s.id === b.id)!.areas : undefined,
      minLevel: poe2 ? POE2_PINNACLES.find(s => s.id === b.id)!.minLevel : undefined
    })),
    news,
    worth,
    // Each line's tool, as All tools draws it.
    toolIcons: Object.fromEntries([...new Set([...news, ...worth].map(n => n.wmType))].map(t => [t, { name: '', art: artFor(t) ?? null, fa: iconFor(t) }])),
    // Those a menu can turn off, and uniques whose worth hangs on a roll nobody has seen.
    modules: MODULES.filter(m => m.group !== 'apt').map(m => m.id),
    variable: [...VARIABLE_ITEMS],
    icons: Object.fromEntries(DOCK_ORDER.map(id => [id, {
      name: DOCK_NAMES[id] ?? DOCK_LIST_NAMES[id],
      ...(id === 'toolkit' ? { art: null, fa: 'fas fa-exclamation' }
        : id === 'whats-new' ? { art: gameIcon(DOCK_ART_ITEMS.whatsNew), fa: 'fas fa-gift' }
          : id === 'trade-live' ? { ...moduleIcon('trade-searches'), fa: 'fas fa-bolt' } : moduleIcon(id))
    }]))
  }
  fs.writeFileSync(path.join(__dirname, `../../crates/dock/data/${game}.json`), JSON.stringify(data, null, 1) + '\n')

  const names = ['', 'Luxurious Hideout', 'Highgate', "Aspirants' Plaza", 'The Feared', ...Object.keys(BOSS_ARENAS)]
  const ids = [...new Set(['', '1_1_1', '1_1_town', '2_6_town', '1_11_town', '1_3_7', 'HideoutLuxurious', 'HeistHub', 'Menagerie_Hub', 'KalguuranSettlersLeague', 'Abyss_Hub', 'SanctumFoyer_Hub',
    'Labyrinth_Airlock', 'Labyrinth_boss_1', 'EndGame_Labyrinth_trials_spikes', 'MapWorldsStrand', 'MapWorldsJungleValley', 'Delve_Main', 'MapHideoutFelled_Claimable', 'MapUberBoss_Monolith', 'MapNewThing', 'Abyss_Depths1',
    ...Object.keys(BOSS_AREAS), ...Object.keys(areas?.file.areas ?? {})])]
  const zones = ids.flatMap(id => (id.length % 5 ? names.slice(0, 3) : names).map(n => [id, n, zoneKind(id, n)]))
  const lines = (poe2 ? ['poe2-lines.txt', 'poe2-real-nights.txt'] : ['campaign-act1.txt', 'lab-merciless.txt', 'mapping-session.txt', 'trade-hideout.txt']).flatMap(logs).slice(0, 4000)
  const levels = [null, 60, 80, 83, 84, 85]
  const prices = priceResolver([])
  const here = (id: string, name: string, level: number | null) => poe2
    ? bosses.filter(b => poe2BossesHere(id, level).includes(b.id))
    : bossesAtLevel(BOSSES.filter(b => zoneKind(id, name) === 'boss' && arenaBosses(id, name).includes(b.id)), level)
  const arena = (poe2 ? POE2_PINNACLES.flatMap(p => p.areas) : Object.keys(BOSS_AREAS)).flatMap(id => levels.map(l => [id, '', l] as const))
  const viscera = JSON.parse(read('renderer/public/data/league/viscera.json'))
  const places = [...new Set(viscera.viscera.flatMap((v: any) => [v.act?.zone, ...v.maps.map((m: any) => m.map.replace(/\s*\(unique [^)]*\)\s*$/i, ''))]).filter(Boolean))] as string[]
  const cases = {
    zones,
    lines: lines.map(l => [l, parseLogLine(l)]),
    bosses: arena.map(([id, name, level]) => [id, level, here(id, name, level).map(b => {
      const r = evaluateBoss(b, emptyBossPrefs(), prices)
      return { id: b.id, hasRates: r.hasRates, drops: cardDrops(r.drops, 99).map(d => [d.name, d.chance]) }
    })]),
    viscera: poe2 ? [] : places.flatMap(p => ['1_1_1', '1_7_2', 'MapWorldsStrand'].map(id => [p, id, visceraHere(viscera, p, actFromAreaId(id)).map(h => [h.v.name, h.boss, h.unsure])])),
    expired: ['1.330.45', '1.330.46', '1.330.47', '1.330.48', '1.330.49', '1.331.0', '1.331.1', '0.0.0-test'].map(v => [v, news.filter(n => !newsExpired(n.since, v)).map(n => n.id)]),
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
