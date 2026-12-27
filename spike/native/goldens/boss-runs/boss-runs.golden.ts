// The boss tables, and what today's app makes of them with made-up prices,
// settings and kill logs of both games. Writes crates/boss-runs/data too: the
// tables come from today's app until it's gone.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { vi } from 'vitest'
import * as Data from '@/assets/data'
import { Poe2Uniques } from '@/assets/data/poe2/wiki'
import { findRow, findVariants, splitJsonBlob } from '@/web/background/price-blob'
import { BOSSES } from '@/web/woke/boss-runs/bosses'
import { bossesAtLevel, cardDrops, evaluateBoss, formatRunTime, luck, parseRunTime, priceResolver, tradeWanted } from '@/web/woke/boss-runs/calc'
import { ESTIMATED_RATES, ESTIMATE_SOURCE_LABEL, estimateUrl } from '@/web/woke/boss-runs/estimates'
import { gamePrefs } from '@/web/woke/boss-runs/game-prefs'
import { nightmareBosses } from '@/web/woke/boss-runs/nightmare'
import { dropNotes, killIcons, luckBar, rateCue, stepFrags, stepRunTime } from '@/web/woke/boss-runs/notes'
import { POE2_ESTIMATE_LABEL, POE2_PINNACLES, buildPoe2Bosses, poe2BossesHere } from '@/web/woke/boss-runs/poe2/bosses'
import { poe2Prices } from '@/web/woke/boss-runs/poe2/runtime'
import { GAME_PROFILES } from '@/web/woke/game-profile'
import { countedPrices, parseDenseChunks } from '@/web/woke/market/parse'
import { arenaBosses } from '@/web/woke/shared/zone'
import { VARIABLE_ITEMS } from '@/web/woke/shared/unid-prices'
import { isPoe2Data } from '@/assets/data'
import { random } from '../sessions/made'

vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: {} }))
vi.mock('@/web/woke/shared/game-log', () => ({ onGameLog: () => () => {}, followGameLog: () => {} }))

// Today's app counts a PoE 2 drop you logged as nothing when its roll sets its
// price: only PoE 1's are looked up. The port takes poe.ninja's price, as the
// drop's own row does.
const byRoll = VARIABLE_ITEMS.has
VARIABLE_ITEMS.has = name => !isPoe2Data() && byRoll(name)

const CRATE = path.resolve(__dirname, '../../crates/boss-runs')
const PUBLIC = path.resolve(__dirname, '../../../../renderer/public')
const save = (name: string, lines: unknown[]) => {
  fs.writeFileSync(path.join(__dirname, `${name}.ndjson.gz`), gzipSync(lines.map(l => JSON.stringify(l)).join('\n') + '\n', { level: 9 }))
  console.log(`${name}: ${lines.length} lines`)
}
const pretty = (rows: unknown[]) => rows.map(r => '  ' + JSON.stringify(r)).join(',\n')

it('writes the tables', () => {
  Data.useGameData('poe1')
  const estimates = (b: any) => b.estimates ?? ESTIMATED_RATES[b.id]
  fs.writeFileSync(path.join(CRATE, 'data/poe1.json'), '[\n' + pretty(BOSSES.map(b => ({
    ...b, drops: b.drops.map(({ variable, ...d }) => d),
    ...(estimates(b) ? { estimates: estimates(b), estimateSource: { label: ESTIMATE_SOURCE_LABEL, url: estimateUrl(b.id) } } : {})
  }))) + '\n]\n')
  const specs = POE2_PINNACLES.map(({ wikiArena, wikiBoss, ...s }) => s)
  fs.writeFileSync(path.join(CRATE, 'data/poe2.json'), `{\n"estimate": ${JSON.stringify(POE2_ESTIMATE_LABEL)},\n"wiki": ${JSON.stringify(GAME_PROFILES.poe2.wiki)},\n"bosses": [\n${pretty(specs)}\n]\n}\n`)
})

const GRAPHS = [[1, 2, 3, 4, 5, 6, 7], [0, 0, 0, 0, 0, 0, 0], [null, null, null, null, 0, 1, 2], [null, 0, null, 1, null, null, 3], [null, null, null, null, null, null, 0], [0, 1, 0, 2, 1, 900, 950], [0, 1, 0, 2, 1, 0, 8000], []]
type R = ReturnType<typeof random>
function blob (r: R, names: string[], poe2: boolean): string {
  const row = (name: string, variant?: string) => JSON.stringify({ name, ...(variant ? { variant } : {}), chaos: r.one([0.4, 1, 3.5, 12, 87.25, 400, 3000, 52000]) * (0.5 + r.rnd()), graph: r.one(GRAPHS) })
  const cat = (type: string, rows: string[]) => `{"type":"${type}","lines":[${rows.join(',')}]}`
  const share = names.filter(() => r.rnd() < 0.8)
  const in_ = (n: number) => share.filter((_, i) => i % 3 === n)
  const variants = poe2 ? ['Runemastered Viper Cap', 'Viper Cap', 'Relic'] : ['1', '20', '21/20c', '6L']
  const uniques = (list: string[]) => list.flatMap(n => r.rnd() < 0.5 ? [row(n)] : variants.filter(() => r.rnd() < 0.6).map(v => row(n, v)))
  const cats = [
    cat('Currency', [JSON.stringify({ name: 'Divine Orb', chaos: 180, graph: [0, 1, 2, 3, 2, 1, 0] }), JSON.stringify({ name: 'Exalted Orb', chaos: 9, graph: [] }), ...in_(0).slice(0, 60).map(n => row(n))]),
    ...(poe2 ? [] : [cat('Fragment', [...share.filter(n => / Fragment$|Map$|Invitation|Echo|Chronicle/.test(n)).map(n => row(n)), row('Ancient Wombgift', '40'), row('Ancient Wombgift', '75'), row('Ancient Wombgift', '84')])]),
    cat('UniqueJewel', uniques(in_(1))), cat('UniqueArmour', uniques(in_(2))),
    ...(poe2 ? [] : [cat('SkillGem', share.filter(n => / Support$/.test(n)).flatMap(n => [row(n, '1'), row(n, '20')])), cat('BaseType', [row('Vaal Regalia', '86')]), cat('Fragment', in_(0).slice(0, 5).map(n => row(n)))])
  ]
  return `{"live":true,"overviews":[${cats.join(',')}]}`
}

function prefs (r: R, bosses: any[], extra: string[]): any {
  const by = (p: number, make: (b: any) => any) => Object.fromEntries(bosses.filter(() => r.rnd() < p).map(b => [b.id, make(b)]))
  const nameOf = (b: any) => r.rnd() < 0.7 && b.drops.length ? r.one(b.drops as any[]).name : r.one(extra)
  const some = (n: number, f: () => any) => Array.from({ length: r.upto(n) }, f)
  const drop = (b: any, qty = true) => ({ name: nameOf(b), ...(r.rnd() < 0.2 ? { variant: r.one(['1', '20', 'x']) } : {}), ...(qty ? { qty: r.one([1, 1, 1, 2, 3]) } : {}) })
  const all = bosses.flatMap(b => b.drops.map((d: any) => d.name)).concat(extra)
  return {
    selected: r.one(bosses).id,
    runSeconds: by(0.2, () => r.one([10, 95, 240, 600])),
    rates: by(0.3, b => Object.fromEntries(some(4, () => [nameOf(b), r.one([0, 0.001, 0.05, 0.5, 1])]))),
    extraDrops: by(0.2, b => some(3, () => drop(b, false))),
    kills: by(0.5, b => Array.from({ length: r.one([1, 4, 5, 19, 20, 33]) }, (_, i) => ({ ts: 1.7e12 + i, drops: some(5, () => drop(b)), ...(r.rnd() < 0.5 ? { league: 'Mirage' } : {}) }))),
    ownEntry: r.rnd() < 0.15,
    plannedRuns: r.one([0, 0, 10, 50, 200]),
    dropToggles: by(0.3, b => Object.fromEntries(some(4, () => [nameOf(b), r.rnd() < 0.5]))),
    priceModes: Object.fromEntries(some(30, () => [r.one(all), r.one(['unid', 'min', 'median', 'custom'])])),
    customPrices: Object.fromEntries(some(30, () => [r.one(all), r.one([0, 5, 1234.5])])),
    ...(r.rnd() < 0.4 ? { skipThin: true } : {}),
    ...(r.rnd() < 0.5 ? { nightmareFrags: r.one([0.5, 1.3, 3, 8, 20]) } : {})
  }
}

const NOTES = (n: any) => [n.key, n.icon ?? n.glyph, n.text, n.warn, n.tip, n.act?.label ?? null]
for (const game of ['poe1', 'poe2'] as const) {
  it(`writes ${game}'s numbers`, () => {
    Data.useGameData(game)
    const poe2 = game === 'poe2'
    const r = random(poe2 ? 5 : 4)
    const uniques = new Poe2Uniques(JSON.parse(fs.readFileSync(path.join(PUBLIC, 'data/poe2/uniques.json'), 'utf8')))
    const table = poe2 ? buildPoe2Bosses(uniques) : BOSSES
    const names = [...new Set([...table, ...(poe2 ? [] : nightmareBosses(2))].flatMap(b => [...b.drops.map(d => d.name), ...b.entry.map(e => e.name)]))]
    const extra = ['Mirror of Kalandra', 'Ancient Wombgift', 'Nobody Knows This', ...[...VARIABLE_ITEMS].slice(0, 12)]
    const lines: unknown[] = []
    for (let i = 0; i < 25; i++) {
      const text = blob(r, [...names, ...extra], poe2)
      const db = splitJsonBlob(text)
      const items = countedPrices(parseDenseChunks(db as any))
      const quotes = Object.fromEntries([...names, ...extra].filter(() => !poe2 && r.rnd() < 0.15).map(n => [n, { chaos: r.one([2, 77.5, 900]), listings: r.upto(400) }]))
      const mine = prefs(r, poe2 ? table : [...table, ...nightmareBosses(2)], extra)
      const tool: any = poe2 ? { wmType: 'woke-boss-runs', sort: 'run', tier: 'uber', selected: 'x', kills: { x: [] }, poe2: mine } : { wmType: 'woke-boss-runs', ...mine }
      const cfg = gamePrefs(tool, poe2)
      const px = poe2
        ? poe2Prices({ findPriceByQuery: (q: any) => (findRow(db, q)?.info ?? null) as any, findPricesByName: (ns: string, n: string) => findVariants(db, ns, n) as any })
        : priceResolver(items, n => quotes[n] ?? null)
      const all = poe2 ? table : [...BOSSES, ...nightmareBosses(cfg.nightmareFrags ?? 2)]
      const bosses = all.map(b => {
        const w = evaluateBoss(b, cfg, px)
        const ready = w.ready && (!poe2 || w.loot > 0)
        const l = ready ? luck(w) : null
        const label = b.estimateSource?.label ?? ESTIMATE_SOURCE_LABEL
        return {
          id: b.id, entry: w.entry, missing: w.entryMissing, loot: w.loot, profit: w.profit, perHour: w.perHour, run: w.runSeconds,
          counts: [w.unpriced, w.unrated, w.estimated, w.excluded, w.kills], varies: w.varies, ready, myLoot: w.myLoot,
          drops: w.drops.map(d => [d.name, d.variant ?? null, d.chance, rateCue(d.rateSource).words, d.qty, d.price, d.value, d.included, d.tooRare, d.priceMode, d.priceSource, d.listings, d.spread && [d.spread.min, d.spread.median, d.spread.max, d.spread.count]]),
          luck: l && [l.beatEntry, l.medianProfit, l.topShare, l.topName, l.runsForTop, l.profitWithoutTop, luckBar(l.topShare).word, luckBar(l.topShare).tip],
          notes: dropNotes(w, { poe2, plannedRuns: cfg.plannedRuns, estimateLabel: label }).map(NOTES),
          wanted: tradeWanted([b], b.id, cfg, px), dear: cardDrops(w.drops, 8).map(d => d.name)
        }
      })
      lines.push({ text, quotes, tool, bosses, icons: Object.values(cfg.kills).slice(0, 3).map((k: any) => killIcons(k[0]).map(d => [d.name, d.qty])) })
    }
    const ids = ['MapWorldsPrimordialBoss4', 'MapWorldsElderArenaUber', 'MapAtziri2', 'MavenHub', 'MapWorldsStrand', 'G3_10', 'MapUberBoss_Monolith', 'MapUberBoss_IronCitadel_Quest', 'Abyss_Pinnacle', 'IncursionTemple']
    lines.push({
      here: ids.flatMap(id => [null, 38, 65, 80, 84, 85].map(l => [id, l, poe2 ? poe2BossesHere(id, l) : bossesAtLevel(BOSSES.filter(b => arenaBosses(id, '').includes(b.id)), l).map(b => b.id)])),
      clock: [0, 9.6, 59.5, 180, 3599.7, 3725].map(s => [s, formatRunTime(s)]),
      typed: ['4:30', '4.5', '270s', '', ' 3 ', '0', '-2', 'x', '1:234', '12:05', '.5', '4:3', 'NaN', 'Infinity', '1e2', '5 s'].map(t => [t, parseRunTime(t)]),
      steps: [225, 230, 10, 14, 5, 229.7].flatMap(s => [1, -1].map(d => [s, d, stepRunTime(s, d as 1)])),
      frags: [0.5, 0.7, 2, 19.8, 20].flatMap(s => [1, -1].map(d => [s, d, stepFrags(s, d as 1)]))
    })
    save(game, lines)
  })
}
