// The tables of League mechanics, and what today's app makes of them with
// made-up prices, settings and logs of both games. Writes crates/mechanics/data
// too: the tables come from today's app until it's gone.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { ref } from 'vue'
import { vi } from 'vitest'
import * as Data from '@/assets/data'
import { splitJsonBlob } from '@/web/background/price-blob'
import { activeGame } from '@/web/woke/game'
import { parseLogLine, useLogReader } from '@/web/woke/campaign/log-parse'
import { emitWokePricesLoaded, setWokeStandIns } from '@/web/woke/market/hook'
import { countedPrices, parseDenseChunks } from '@/web/woke/market/parse'
import type { PriceItem } from '@/web/woke/market/types'
import { MECHANICS, expeditionRows, mechanicForZone, priceGroup, priceScarabs, weekChange } from '@/web/woke/mechanics/data'
import type { Mechanic, PriceGroup } from '@/web/woke/mechanics/data'
import { BEAST_FAMILIES, GROUP_FAMILY, beastKind } from '@/web/woke/mechanics/beast-kinds'
import { DIVISIONS, DIVISION_SHORT, MEMBERS, REWARDS, adviceFor, rewardFirst, slotKey } from '@/web/woke/mechanics/betrayal'
import { useBetrayalSlots } from '@/web/woke/mechanics/betrayal-slots'
import { GUIDE, GUIDE_GROUPS, KIND_LABEL } from '@/web/woke/mechanics/guide'
import { barWidth, rankTag } from '@/web/woke/mechanics/price-rows'
import { poe2PriceItems, useGameMechanics } from '@/web/woke/mechanics/poe2-set'
import { POE2_GUIDE, POE2_MECHANICS, POE2_NPC_MECHANIC } from '@/web/woke/mechanics/poe2/mechanics'
import { NPC_MECHANIC, expeditionVendorForSpeaker, zoneTracker } from '@/web/woke/mechanics/zone'
import { poe2LogEvent } from '@/web/woke/poe2/client-log'
import { thinMark } from '@/web/woke/shared/thin-market'
import { MECHANIC_ICONS } from '@/web/woke/ui/game-icons'
import { madeLog, random } from '../sessions/made'
import type { Random } from '../sessions/made'

// The app's look sets itself on the page; there's none here.
vi.hoisted(() => {
  const any: any = new Proxy(() => any, { get: (_, k) => k === Symbol.toPrimitive ? () => '' : any, set: () => true })
  const g = globalThis as any
  g.document ??= any
  g.window ??= Object.assign(g, { addEventListener () {}, removeEventListener () {} })
})
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: { sendEvent () {}, onEvent: () => ({ abort () {} }) } }))
vi.mock('@/web/background/Prices', () => ({ usePoeninja: () => ({}) }))

const CRATE = path.resolve(__dirname, '../../crates/mechanics')
const ROOT = path.resolve(__dirname, '../../../..')
const read = (p: string) => JSON.parse(fs.readFileSync(path.join(ROOT, p), 'utf8'))
const save = (name: string, lines: unknown[]) => {
  fs.writeFileSync(path.join(__dirname, `${name}.ndjson.gz`), gzipSync(lines.map(l => JSON.stringify(l)).join('\n') + '\n', { level: 9 }))
  console.log(`${name}: ${lines.length} lines`)
}
const BEASTS_SRC = fs.readFileSync(path.join(ROOT, 'renderer/src/web/woke/mechanics/beast-kinds.ts'), 'utf8')

// ---- the tables ----

const re = (r?: RegExp) => r && (r.flags.includes('i') ? '(?i)' : '') + r.source
const TAGGED = ['Exotic Coinage', 'Scrap Metal', 'Astragali', 'Burial Medallion', 'Vivid Crystallised Lifeforce', 'Primal Crystallised Lifeforce', 'Wild Crystallised Lifeforce']
function groupTable (g: PriceGroup) {
  const row = (name: string) => ({ name, type: '', variant: '', chaos: 1, gaps: 0 }) as PriceItem
  const beasts = g.types?.includes('Beast')
  const tags = beasts || !g.tag ? undefined : Object.fromEntries(TAGGED.map(n => [n, g.tag!(row(n))]).filter(t => t[1]))
  const cut = !g.rowName ? undefined : g.itemIcons ? 'Tattoo of the ' : ' Crystallised'
  return {
    label: g.label, types: g.types, match: re(g.match), unit: g.unit, limit: g.limit, unranked: g.unranked, cheapest: g.cheapest, tags, cut,
    // A Tattoo's kind is the tribe in its name; a beast's is its family.
    kinds: g.kinds?.map(k => ({ id: k.id, label: k.label, ...(beasts ? { icon: k.icon } : { item: `Tattoo of the ${k.id} Makanga` }) })),
    of: g.kinds && (beasts ? 'beast' : 'tribe')
  }
}
const mechTable = (m: Mechanic, guide: any) => {
  const own = MECHANIC_ICONS[m.id] ?? {}
  return {
    id: m.id, label: m.label, sign: m.icon, items: [m.art, own.item].filter(Boolean), icon: own.src,
    groups: m.groups.map(groupTable), scarabs: re(m.scarabs), tips: m.tips, zone: re(m.zone), league: m.notDefault, all: m.glanceAll, guide: guide[m.id]
  }
}
it('writes the tables', () => {
  Data.useGameData('poe1')
  const names = [...BEASTS_SRC.slice(BEASTS_SRC.indexOf('GROUP_BEASTS')).split('// The game\'s')[0].matchAll(/^ {4}(?:'([^']+)'|"([^"]+)")/gm)].map(m => m[1] ?? m[2])
  const beasts: Record<string, string[]> = {}
  for (const n of names) (beasts[beastKind(n)!.group] ??= []).push(n)
  const page = { kinds: KIND_LABEL, groups: GUIDE_GROUPS }
  const lines = (o: Record<string, unknown>) => '{\n' + Object.entries(o).map(([k, v]) => `${JSON.stringify(k)}: ` + (Array.isArray(v) ? '[\n' + v.map(x => '  ' + JSON.stringify(x)).join(',\n') + '\n]' : JSON.stringify(v))).join(',\n') + '\n}\n'
  const vendors = Object.fromEntries([...Object.keys(NPC_MECHANIC), ...Object.keys(POE2_NPC_MECHANIC)].map(n => [n, expeditionVendorForSpeaker(`] ${n}: x`)]).filter(v => v[1]))
  fs.writeFileSync(path.join(CRATE, 'data/poe1.json'), lines({
    mechanics: MECHANICS.map(m => mechTable(m, GUIDE)), speakers: NPC_MECHANIC, vendors, page,
    families: BEAST_FAMILIES.map(f => [f.id, f.short, f.icon]),
    beasts: Object.entries(beasts).map(([group, names]) => ({ group, family: beastKind(names[0])!.family, names })),
    divisions: DIVISIONS.map((d, i) => [d, DIVISION_SHORT[i]]), members: MEMBERS.map(m => [m, REWARDS[m]])
  }))
  expect(new Set(Object.values(beasts).map(b => beastKind(b[0])!.family)).size).toBe(new Set(Object.values(GROUP_FAMILY)).size)
  fs.writeFileSync(path.join(CRATE, 'data/poe2.json'), lines({ mechanics: POE2_MECHANICS.map(m => mechTable(m, POE2_GUIDE)), speakers: POE2_NPC_MECHANIC, vendors, page }))
})

// ---- prices ----

const GRAPHS = [[1, 2, 3, 4, 5, 6, 7], [0, 0, 0, 0, 0, 0, 0], [null, null, null, null, 0, 1, 2], [null, 0, null, 1, null, null, 3], [null, null, null, null, null, null, 0], [0, 1, 0, 2, 1, 900, 950], [0, 1, 0, 2, 1, 0, 8000], [30, 20, 10, 5, 0, -5, -10], []]
type Row = [type: string, name: string, variant: string]
function pool (poe2: boolean): Row[] {
  if (!poe2) {
    const rows: Row[] = read('testing/fixtures/drops/poe1-prices.json').items.map((i: any) => [i[0], i[1], i[2]])
    const kinds = new Set(MECHANICS.flatMap(m => m.groups.flatMap(g => g.types ?? [])).concat('Thread', 'Fragment', 'Scarab', 'Currency'))
    const made: Row[] = [...['Sulphite Scarab', 'Sulphite Scarab of Fumes', 'Legion Scarab of Officers', 'Blight Scarab', 'Breach Scarab of Splintering', 'Ritual Scarab', 'Betrayal Scarab of Reinforcements'].map(n => ['Scarab', n, ''] as Row),
      ...['Legion', 'Ritual', 'Frayed', 'Harvest', 'Betrayal', 'Breach'].map(n => ['Fragment', `${n} Thread`, ''] as Row), ['Fragment', 'Breach Thread Holder', ''], ['Fragment', 'Royal Visage', ''], ['Beast', 'Black Morrigan', ''], ['Beast', 'Nobody Knows This', ''], ['Tattoo', 'Honoured Tattoo of the Sky', ''],
      ...['', '5L', '6L', 'x'].map(v => ['UniqueArmour', 'Replica Farrul\'s Fur', v] as Row), ...['5L', '6L'].map(v => ['UniqueWeapon', 'Replica Only Linked', v] as Row)]
    return [...rows.filter(r => kinds.has(r[0])), ...made]
  }
  const all = fs.readFileSync(path.join(ROOT, 'renderer/public/data/poe2/en/items.ndjson'), 'utf8').trim().split('\n').map(l => JSON.parse(l)).map(i => i.refName as string)
  const listed = [...new Set(all)].filter(n => POE2_MECHANICS.some(m => m.groups.some(g => g.match!.test(n)))).concat(...[1, 7, 20].map(l => `Thaumaturgic Flux (Level ${l})`), 'Mirror of Kalandra', 'Exotic Coinage', 'Mark of Silas')
  return [...new Set(listed)].map((n, i) => [['Ritual', 'Currency', 'Verisium', 'Fragments'][i % 4], n, ''])
}
function blob (r: Random, rows: Row[], share: number, poe2: boolean): string {
  const by: Record<string, string[]> = {}
  const est: Record<string, string[]> = {}
  const line = (n: string, v: string, chaos: number, more = {}) => JSON.stringify({ name: n, ...(v ? { variant: v } : {}), chaos, graph: r.one(GRAPHS), ...more })
  const cost = () => Math.round(r.one([0.02, 0.4, 1, 3.5, 12, 12, 87.25, 400, 52000]) * (r.rnd() < 0.5 ? 1 : 0.5 + r.rnd()) * 1000) / 1000
  const vol = () => poe2 && r.rnd() < 0.6 ? { vol: r.one([0, 0.03, 0.049, 0.05, 2, 900]) } : {}
  for (const [t, n, v] of rows) {
    if (r.rnd() < share) (by[t] ??= []).push(line(n, v, cost(), vol()))
    if (poe2 && r.rnd() < 0.3) (est[t] ??= []).push(line(n, v, cost()))
  }
  const cats = Object.entries(by).map(([t, l]) => `{"type":"${t}","lines":[${l.join(',')}]}`)
  if (r.rnd() < 0.5) cats.push(...Object.entries(est).map(([t, l]) => `{"type":"${t}","est":1,"lines":[${l.join(',')}]}`))
  if (!cats.length) cats.push(`{"type":"Currency","lines":[${line('Orb of Alchemy', '', 0.1)}]}`)
  return `{"live":true,"overviews":[${cats.join(',')}]}`
}

const rowOf = (row: any) => [row.item.name, row.item.type, row.item.variant, row.chaos, row.tag ?? null, row.kind?.id ?? null, row.rowName ?? null, Boolean(row.item.day1)]
// MechanicPrices.vue. Today's app judges a thin market in PoE 2 by PoE 1's
// rule, so its switch does nothing there: the port asks the game's own rule.
function shown (mech: Mechanic, items: PriceItem[], skipThin: boolean, picked: string | null, poe2: boolean) {
  const thin = (i: PriceItem) => !i.day1 && thinMark(i, poe2) != null
  const offKind = (g: PriceGroup) => (item: PriceItem) => picked != null && g.kindOf != null && g.kindOf(item) !== picked
  return mech.groups.map(g => {
    const off = offKind(g)
    const rows = priceGroup(g, items, item => off(item) || (skipThin && thin(item)))
    const live = rows.filter(r => !r.item.day1)
    const of = { rows, best: live[0], next: live[1], max: Math.max(0, ...(live.length ? live : rows).map(r => r.chaos)), unranked: g.unranked }
    return { thinOnly: skipThin && !rows.length && priceGroup(g, items, off).length > 0, rows: rows.map(row => [...rowOf(row), rankTag(row, of), barWidth(row.chaos, of.max), thin(row.item)]) }
  })
}
function betrayal (r: Random, items: PriceItem[]) {
  const key = () => slotKey(r.one(MEMBERS), r.upto(4))
  const some = <T>(n: number, f: () => T): T[] => Array.from({ length: r.upto(n) }, f)
  const config: any = {
    betrayalStars: [...new Set(some(6, key))],
    betrayalOverrides: Object.fromEntries(some(8, () => [key(), r.one(['Fossils', 'Essences', 'Catalysts', 'Legion splinters', 'Expedition currency', 'Map fragments', 'Breach splinters', 'Orb of Unmaking', '  Ancient Orbs ', ' ', 'Something else', 'Embers of the Divine', 'Embers of a Very Long name'])])),
    ...(r.rnd() < 0.8 ? { betrayalAt: Object.fromEntries(some(9, () => [r.one(MEMBERS), r.upto(4)])) } : {})
  }
  const b = useBetrayalSlots(() => config, ref(items) as any)
  const vals = b.slots.value.map(s => s.chaos).filter((c): c is number => c != null).sort((x, y) => y - x)
  const hot = vals.length ? vals[Math.max(0, Math.ceil(vals.length * 0.1) - 1)] : Infinity
  return {
    config,
    slots: b.slots.value.map(s => [s.key, s.reward, rewardFirst(s.reward), s.chaos, s.bestName ?? null, s.upTo ?? null, s.count ?? null, s.starred, s.chaos != null && s.chaos >= hot]),
    glance: b.glanceBetrayal.value.map(s => s.key), goals: b.goalRows.value.map(g => [g.member, g.di, g.done, g.nowLabel]), done: b.goalsDone.value,
    advice: MEMBERS.map(m => { const a = adviceFor(m, b.goals.value, b.betrayalAt.value); return [a.kind, a.text] }),
    // A division's rows, as the window sorts them.
    division: DIVISIONS.map((_, di) => b.slots.value.filter(s => s.di === di).sort((x, y) => Number(y.starred) - Number(x.starred) || (y.chaos ?? -1) - (x.chaos ?? -1)).map(s => s.member))
  }
}

for (const game of ['poe1', 'poe2'] as const) {
  it(`writes ${game}'s answers`, async () => {
    Data.useGameData(game)
    ;(activeGame as any).value = game
    const poe2 = game === 'poe2'
    useLogReader(poe2 ? poe2LogEvent : null)
    if (poe2) await useGameMechanics()
    const mechs = poe2 ? POE2_MECHANICS : MECHANICS
    const r = random(poe2 ? 12 : 11)
    const rows = pool(poe2)
    const lines: unknown[] = []
    for (let n = 0; n < 24; n++) {
      const text = blob(r, rows, r.one([0.02, 0.15, 0.5, 1]), poe2)
      const db = splitJsonBlob(text) as any[]
      let items: PriceItem[]
      if (poe2) {
        setWokeStandIns(db, 'Here')
        emitWokePricesLoaded('Here', db.filter(c => !c.lookupOnly))
        items = poe2PriceItems()
      } else items = countedPrices(parseDenseChunks(db.filter(c => !c.lookupOnly)))
      const skip = r.rnd() < 0.6
      lines.push({
        text, skip,
        mechs: mechs.map(m => {
          const kinds = m.groups.find(g => g.kinds)?.kinds
          const picked = kinds && r.rnd() < 0.5 ? r.one(kinds).id : null
          return { id: m.id, picked, groups: shown(m, items, skip, picked, poe2), scarabs: m.scarabs ? priceScarabs(m.scarabs, items).map(rowOf) : [] }
        }),
        ...(poe2 ? {} : { expedition: expeditionRows(items).map(row => [row.item.name, weekChange(row)]), betrayal: betrayal(r, items) })
      })
    }
    // Where you are: what each line of a log makes of it.
    const talk = (who: string) => `2026/10/03 14:00:00 1 abc [INFO Client 99] ${who}: Hello there.`
    const speakers = [...Object.keys(NPC_MECHANIC), 'Dannig', 'Tujen', 'Gwennen', 'Zana', '#Rog', '@From Rog', '%Oshabi', '$Alva, Master Explorer', '<GUILD> Rog']
    const logs = Array.from({ length: 12 }, () => {
      const log = madeLog(r, poe2, 60).flatMap(l => r.rnd() < 0.25 ? [l, talk(r.one(speakers))] : [l])
      let mech: string | null = null
      let vendor: string | null = null
      const feed = zoneTracker(id => { mech = id }, v => { vendor = v })
      // Today a place's name changes what its id said: PoE 2's castles "Lost Men
      // Ritual Site" and "Menacing Ritual Site" flip to Ritual. The port keeps the id's.
      let byId = false
      return log.map(l => {
        const ev = parseLogLine(l)
        if (ev?.kind === 'area') byId = mechanicForZone(ev.areaId) != null
        feed(l, ev?.kind === 'zone' && byId ? null : ev)
        return [l, mech, vendor]
      })
    })
    const ids = [...new Set([...Object.keys(read('renderer/public/data/poe2/areas.json').areas ?? {}), 'Delve_Main', 'KalguuranSettlersLeague', 'Kingsmarch', 'Azurite Mine', 'The Rogue Harbour', 'HeistHub', 'AfflictionTown', 'HideoutRitualLeague', 'Twisted Domain', 'Sanctum_1', 'Trial of Chaos', 'TrialofChaos', 'delve', ''])]
    lines.push({ logs, zones: ids.map(id => [id, mechanicForZone(id)?.id ?? null]) })
    save(game, lines)
  })
}
