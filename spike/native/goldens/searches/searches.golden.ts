// Random saved lists through today's folder, sort, view, filter and link rules;
// the ready-made Levelling folder put into them; the pictures of searches. And
// the ready-made searches themselves, which crates/searches ships as links.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import * as Data from '@/assets/data'
import * as W from '@/web/woke/trade-searches/widget'
import type { TradeSearchEntry, TradeSearchList } from '@/web/woke/trade-searches/widget'
import { gameLeagueOf, gameWithLeague } from '@/web/woke/trade-searches/game-list'
import { PRESETS, addLevelling, levellingSearches } from '@/web/woke/trade-searches/levelling'
import { savedItems, savedLookup } from '@/web/woke/search/lookups/saved'
import { moveBuildFolderLinks } from '@/web/woke/trade-searches/build-links'
import { forgetNames, statTradeIds } from '@/web/woke/search/lookups/trade-words'
import { poe2StatIds } from '@/web/woke/search/poe2/trade-words'

vi.mock('@/web/price-check/trade/common', () => ({ getTradeEndpoint: () => 'www.pathofexile.com' }))

let seed = 41
const rnd = () => {
  seed = (seed + 0x6D2B79F5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const one = <T>(list: readonly T[]): T => list[Math.floor(rnd() * list.length)]
const some = (n: number) => Math.floor(rnd() * n)
const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v))

const TYPED = ['ma', 'mag', 'Mageblood', 'spark 20', 'orb exal', 'elan', 'Élan', 'uncat', 'gems', 'tagged', 'eblood', 'boots fire', 'levelling', 'x y', 'rings ', 'a b c', 'https', '   ']
const NOW = 1_800_000_000_000
const q = (query: unknown) => encodeURIComponent(JSON.stringify({ query }))
const LINKS = [
  'https://www.pathofexile.com/trade/search/Standard/abc', 'https://www.pathofexile.com/trade/search/Hardcore%20Mirage/abc/live', 'https://www.pathofexile.com/trade/search/Mirage/abc/live/?x=1',
  'https://www.pathofexile.com/trade/exchange/Mirage/abc', 'https://www.pathofexile.com/trade2/search/poe2/Fate%20of%20the%20Vaal/xyz', 'https://www.pathofexile.com/trade2/exchange/poe2/Standard/xyz/live#a',
  'https://www.pathofexile.com/trade/search/50%/abc', 'https://www.pathofexile.com/trade', 'https://poe.ninja/builds', 'http://example.com/trade/search/A/b/trade/search/C/d', 'javascript:alert(1)', 'file:///c:/x', '', 'no link', ' https://www.pathofexile.com/trade/search/A/b ', 'HTTPS://WWW.PATHOFEXILE.COM/trade/search/Standard?q={}', 'https://', 'https:/one.slash/trade/search/x',
  `https://www.pathofexile.com/trade/search/Standard?q=${q({ name: 'Mageblood', type: 'Heavy Belt' })}`, `https://www.pathofexile.com/trade/search/Standard?q=${q({ name: { option: 'Goldrim', discriminator: 'x' } })}`,
  `https://www.pathofexile.com/trade/search/Standard?q=${q({ type: { option: 'Two-Toned Boots' } })}`, `https://www.pathofexile.com/trade/search/Standard?a=b&q=${q({ type: 'Spark' })}#z`, `https://www.pathofexile.com/trade2/search/poe2/Standard?q=${q({ name: 'Tabula Rasa' })}`,
  'https://www.pathofexile.com/trade/search/Standard?q={"query":{"type":"Chaos+Orb"}}', 'https://www.pathofexile.com/trade/search/Standard?q=%7Bbroken', `https://www.pathofexile.com/trade/search/Standard?q=${q({ name: 'Not An Item', type: 'Divine Orb' })}`
]
const NAMES = ['', 'Mageblood live snipe', 'Two-Toned Boots: Fire Resistance, Life', 'Spark 21/20', 'mageblood', 'Zed', 'élan', 'Elan', 'Chaos Orb', 'Headhunter (cheap)', 'Goldrim - for the alt', 'A  b   c', 'Exalted Orb, bulk', 'Rings', 'x — y', 'Spark one two three four five', 'Tabula Rasa 6L']
const FOLDERS = ['', '', ' ', 'Gems', 'Gems/Awakened', 'gems', ' Rings ', 'Élite', 'Uncategorized', 'Levelling/x', 'leveling', 'Builds/Mine/Deep', 'Zed', 'a//b']
const ICONS = [undefined, undefined, 'item:Divine Orb', 'mechanic:map', 'mechanic:heist', 'item:Nothing Real']

function list (): TradeSearchList {
  const entries: TradeSearchEntry[] = Array.from({ length: some(9) }, (_, i) => ({
    ...W.emptyEntry([]), id: (i * 7) % 11 + 1, name: one(NAMES), url: one(LINKS), category: one(FOLDERS), tags: rnd() < 0.3 ? [one(NAMES), 'tagged'] : [], notes: rnd() < 0.3 ? 'Some Note' : '',
    ...(rnd() < 0.3 ? { pinned: rnd() < 0.8 } : {}), ...(rnd() < 0.6 ? { lastOpened: NOW - one([0, 1, 6, 7, 7, 30]) * 86_400_000 - some(2), openCount: some(4) } : {})
  }))
  const names = [...new Set(Array.from({ length: some(4) }, () => one(FOLDERS).trim()).filter(Boolean))]
  const l: TradeSearchList = { entries }
  if (names.length || rnd() < 0.5) l.folders = names.map(name => { const icon = one(ICONS); return icon ? { name, icon } : { name } })
  if (rnd() < 0.3) l.closedFolders = [one(FOLDERS)]
  return l
}

it('writes the searches goldens', async () => {
  const out: unknown[] = []
  for (const url of LINKS) {
    for (const game of ['poe1', 'poe2'] as const) {
      const p2 = game === 'poe2'
      out.push({ kind: 'link', game, url, valid: W.isValidUrl(url), live: W.isLiveSearch(url), league: gameLeagueOf(url, p2), to: ["Hardcore Mirage", "It's (a) 50% $& é", 'Standard', ''].map(l => [l, gameWithLeague(url, l, p2)]) })
    }
  }
  for (let n = 0; n < 400; n++) {
    const l = list()
    const v: Record<string, unknown> = { kind: 'list', now: NOW, list: copy(l), folders: W.folderNames(l) }
    v.views = Object.fromEntries(['all', 'pinned', 'recent', 'live', 'folder:Gems'].map(k => [k, l.entries.filter(e => W.inView(e, k, NOW)).map(e => e.id)]))
    v.sorts = Object.fromEntries((['opened', 'name', 'count', 'added'] as const).map(k => [k, W.pinnedFirst(W.sortEntries(l.entries, k)).map(e => e.id)]))
    v.found = ['', ' SPARK ', 'tagged', 'note', 'é', 'trade2', 'gems'].map(f => [f, l.entries.filter(e => W.matchesFilter(e, f)).map(e => e.id)])
    const iconed = copy(l)
    const folder = one(FOLDERS.filter(f => f.trim()))
    W.ensureFolder(iconed, folder).icon = 'item:Vaal Orb'
    v.icon = [folder, iconed.folders]
    out.push(v)
  }
  const links = { 'a.xml': 'Gems', 'b.xml': 'Gems/Awakened', 'c.xml': 'Gemsy', 'd.xml': 'Zed' }
  // The Ctrl + Space search's answers from such a list, the same in both games.
  for (let n = 0; n < 120; n++) {
    const l = list()
    const find = savedLookup(savedItems({ trade: l.entries }))
    out.push({ kind: 'box', list: l, found: TYPED.map(t => [t, find(t, {} as never)]) })
  }
  for (const [from, to] of [['Gems', 'Stones/Gems'], ['Zed', 'Gems'], ['Nope', 'x']]) {
    const w = { wmType: 'woke-pob-builds', tradeFolders: { ...links } }
    moveBuildFolderLinks([w], from, to)
    out.push({ kind: 'builds', from, to, was: links, now: w.tradeFolders })
  }
  const pools = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../../renderer/public/data/poe2/explicit-pools.json'), 'utf8'))
  const presets: Record<string, unknown> = {}
  for (const game of ['poe1', 'poe2'] as const) {
    Data.useGameData(game)
    await Data.init()
    forgetNames()
    const made = levellingSearches(game === 'poe2' ? poe2StatIds(() => pools) : statTradeIds, 'LEAGUE')
    expect(made.map(s => s.name)).toEqual(PRESETS[game].flatMap(f => f.searches.map(s => s[0])))
    presets[game] = made.map(s => [s.folder, s.name, s.url])
    for (let n = 0; n < 60; n++) {
      const l = list()
      const was = copy(l)
      const league = one(['Mirage', "Hardcore Mirage's"])
      addLevelling(l, levellingSearches(game === 'poe2' ? poe2StatIds(() => pools) : statTradeIds, league))
      out.push({ kind: 'levelling', game, league, was, now: copy(l) })
    }
    // One start of the app has one game's pictures and keeps them: each game gets its own.
    vi.resetModules()
    const fresh = await import('@/assets/data')
    fresh.useGameData(game)
    await fresh.init()
    const { searchArt, searchItem } = await import('@/web/woke/trade-searches/search-art')
    for (const url of LINKS) for (const name of NAMES) out.push({ kind: 'art', game, url, name, art: searchArt({ url, name }), item: searchItem({ url })?.name ?? null })
  }
  Data.useGameData('poe1')
  fs.writeFileSync(path.join(__dirname, '../../crates/searches/src/levelling.json'), JSON.stringify(presets, null, 1) + '\n')
  fs.writeFileSync(path.join(__dirname, 'searches.ndjson.gz'), gzipSync(out.map(o => JSON.stringify(o)).join('\n'), { level: 9 }))
})
