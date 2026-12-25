// What today's Ctrl + Space search says of Net worth in both games, for
// crates/net-worth's offers. An item with its own mods is written beside its
// card, as the text it would be copied as.
import { random, save } from './made'

process.env.TZ = 'Australia/Melbourne'
const { netWorthLookup, worthSellingLookup } = await import('@/web/woke/search/lookups/net-worth')
const { runsLookup } = await import('@/web/woke/search/lookups/runs')
const { salesLookup } = await import('@/web/woke/search/lookups/sales')
const { listedLookup } = await import('@/web/woke/search/lookups/listed')
const { pobItemText } = await import('@/web/woke/pob-builds/item-text')
const { NINJA_CURRENCY } = await import('@/web/woke/net-worth/sales')
const U = await import('@/web/woke/ui/small-unit')
const MIN = 60_000
const DAY = 1440 * MIN
const NOW = Date.UTC(2026, 11, 25, 3, 20)

const ITEMS: Array<[string, string, string, number]> = [
  ['', 'Divine Orb', '', 5], ['Headhunter', 'Leather Belt', 'Leather Belt', 3], ['Doom Loop', 'Sapphire Ring', 'Sapphire Ring', 2], ['', "Seething Divine Life Flask of Staunching", 'Divine Life Flask', 1],
  ['', 'Empower Support', '', 4], ['', 'The Doctor', '', 6], ["Kaom's Heart", 'Glorious Plate', 'Glorious Plate', 9], ['Tabula Rasa', 'Simple Robe', 'Simple Robe', 10], ['', 'Ambush Scarab of Containment', '', 0], ['Black Mórrigan', 'Farric Goliath', '', 0]
]
// As the trade site sends the mods: PoE 1 in words, PoE 2 with links in brackets.
const mods = (poe2: boolean, x: any, r: any) => ({
  name: x.name, typeLine: x.typeLine, baseType: x.baseType, frameType: x.frameType, ilvl: 60 + r.upto(26), ...(r.rnd() < 0.2 ? { corrupted: true } : {}),
  implicitMods: r.one([[], [poe2 ? '+[25] to [Resistances|Fire Resistance]' : '+25% to Cold Resistance']]),
  explicitMods: r.one(poe2 ? [['+88 to maximum Life', '+31% to [Resistances|Lightning Resistance]'], ['Adds 3 to 12 [Physical|Physical] Damage to [Attack|Attacks]']] : [['+88 to maximum Life', '+31% to Lightning Resistance'], ['Adds 3 to 12 Physical Damage to Attacks']]),
  ...(r.rnd() < 0.4 ? { craftedMods: ['+12% to Chaos Resistance'] } : {}), ...(r.rnd() < 0.3 ? { fracturedMods: ['+40 to Strength'], fractured: true } : {}), ...(poe2 && r.rnd() < 0.5 ? { runeMods: ['+14% to [Resistances|Cold Resistance]'] } : {}),
  ...(!poe2 && r.rnd() < 0.5 ? { sockets: [{ group: 0, sColour: 'R' }, { group: 0, sColour: 'G' }, { group: 1, sColour: 'B' }] } : {})
})
// The cards without their items' mods, and those in the order they are met.
const split = (cards: any[]) => {
  const own: Array<string | null> = []
  // A card has it as `tip`, a row as `item`.
  const bare = (at: 'tip' | 'item') => (x: any): any => {
    if (!x[at]) return x
    const { content, ...named } = x[at]
    own.push(content ? pobItemText(content.item) : null)
    return { ...x, [at]: named }
  }
  const said = cards.map(c => { const top = bare('tip')(c); return { ...top, sections: c.sections.map((s: any) => s.rows ? { ...s, rows: s.rows.map(bare('item')) } : s) } })
  return [said, own]
}
const QUERIES = ['per', 'per hour', 'Per  Hour', 'pro', 'profit', 'profit per', ' net worth ', 'net', 'c/h', 'div/h', 'inco', 'income', 'sell', 'sel', 'worth', 'worth selling', 'what', 'dump', 'fall', 'falling',
  'run', 'ru', 'runs', 'strat', 'strategies', 'boss run', 'best', 'last', 'last run', 'last ambush', 'run ambush', 'ambush', 'run su', 'summary', 'tips', 'cost', 'compare', 'past runs', 'crafting', 'run craft',
  'sold', 'SALES', 'sal', 'my sales', 'trade history', 'divine', 'head hunter', 'headhunter', 'kaoms', 'kaom\'s heart', 'doom', 'ring', 'morrigan', 'orb', 'the', 'empower', 'flask', 'a', '  ', 'scarab',
  'listed', 'list', 'listings', 'pending', 'unsold', 'faustus', 'faustus li', 'my l']

it('writes the search', () => {
  const out: any[] = []
  const r = random(4177)
  const t = random(909)
  for (let n = 0; n < 60; n++) {
    const poe2 = n % 5 === 4
    const divine = r.one([null, 190, 212.7])
    const exalt = poe2 ? r.one([0.7, 12]) : undefined
    U.setExaltRate(exalt)
    const now = NOW + r.upto(3 * 1440) * MIN
    const num = () => r.one([0, 0.5, 3, 12.34, 99.96, 190, 999.5, 12345]) * (1 + r.rnd()) * (r.rnd() < 0.3 ? -1 : 1)
    const maybe = <T>(p: number, v: () => T) => r.rnd() < p ? v() : undefined
    const hour = () => { const ok = r.rnd() < 0.7; return { perHour: ok ? num() : null, playMs: r.upto(200) * MIN, hubMs: r.one([0, 30_000, 22 * MIN]), offMs: r.one([0, 9 * MIN, 130 * MIN]), ...(!ok && r.rnd() < 0.5 ? { hubOnly: true } : {}) } }
    const glance: any = n % 9 === 8 ? null : {
      league: 'L', at: now - r.one([0, 20_000, 7 * MIN, 95 * MIN]), chaos: 900, netChaos: null, divine: r.one([null, 200, divine]), perHourChaos: null, todayChaos: null,
      ...(r.rnd() < 0.9 ? { rates: { '1h': hour(), '2h': hour(), '3h': hour(), today: hour(), fromLog: r.rnd() < 0.7, withHub: r.rnd() < 0.4, withOff: r.rnd() < 0.3 } } : {}),
      ...(r.rnd() < 0.9 ? { selling: Array.from({ length: r.upto(4) }, (_, i) => ({ name: ITEMS[i][1], count: r.one([1, 3, 1250.5]), chaos: Math.abs(num()), d1: -r.rnd(), d7: r.rnd() - 0.8, lostChaos: Math.abs(num()), ...(i === 1 ? { tip: 'Headhunter' } : {}) })) } : {})
    }
    const top = () => maybe(0.6, () => ({ name: r.one(['Mageblood', 'Divine Orb']), chaos: Math.abs(num()) }))
    const start = now - r.upto(400) * MIN
    const run: any = r.rnd() < 0.3 ? null : {
      league: 'L', name: r.one(['Ambush farm', 'Crafting rings', 'T17']), startAt: start, at: now - 5 * MIN, profitChaos: num(), maps: r.one([0, 1, 12, 44]), ...(r.rnd() < 0.4 ? { fights: r.one([1, 30]) } : {}), perHourChaos: null,
      ...(r.rnd() < 0.2 ? { craft: true } : {}), ...(r.rnd() < 0.7 ? { time: { map: r.upto(60) * MIN, play: r.upto(9) * MIN, hub: r.upto(40) * MIN, off: r.upto(40) * MIN }, timeTo: now - 5 * MIN } : {}),
      costPerMapChaos: r.one([null, 0, 31.4, 250]), divine: r.one([null, 200]), ...(r.rnd() < 0.3 ? { faustusChaos: num() } : {}), top: top()
    }
    const board: any = r.rnd() < 0.2 ? null : { league: 'L', rows: Array.from({ length: r.upto(9) }, (_, i) => ({ name: `Farm ${i}`, count: 1, maps: r.one([0, 1, 40]), fights: r.one([0, 0, 1, 6]), profitChaos: num(), perMapChaos: r.one([null, num(), num(), num()]), perHour: { play: r.one([null, num()]), hub: r.one([null, num()]), all: num() }, small: r.rnd() < 0.4 })) }
    const last: any = r.rnd() < 0.2 ? null : {
      league: 'L', id: 'x', name: r.one(['Ambush farm', 'Bosses']), startAt: start - 300 * MIN, stoppedAt: start, profitChaos: num(), maps: r.one([0, 1, 33]), ...(r.rnd() < 0.4 ? { fights: r.one([1, 8]) } : {}), perMapChaos: r.one([null, num()]), usualPerMapChaos: r.one([null, num()]),
      ...(r.rnd() < 0.5 ? { best: { name: 'Mageblood', chaos: Math.abs(num()) } } : {}), tips: r.rnd() < 0.5 ? [] : [{ lead: 'Slow maps', text: 'Three took over 5 minutes.' }, { lead: 'Costs', text: 'More than usual.' }]
    }
    const names = poe2 ? { exalted: 'Exalted Orb', regal: 'Regal Orb' } : NINJA_CURRENCY
    const prices: Record<string, number> = { 'Exalted Orb': exalt ?? 11, 'Regal Orb': 0.8, 'Vaal Orb': 1.5, 'Orb of Annulment': 6 }
    const sale = (i: number, back: number): any => {
      const [name, typeLine, baseType, frameType] = r.one(ITEMS)
      return { id: `s${i}`, at: now - r.upto(back) * MIN, name, typeLine, baseType, frameType, icon: r.rnd() < 0.5 ? 'https://web.poecdn.com/x.png' : '', stack: r.one([1, 1, 12]), ...(frameType === 4 ? { gemLevel: 4, quality: r.one([0, 20]) } : {}), price: { amount: r.one([1, 2.5, 40]), currency: r.one(['chaos', 'divine', 'exalted', 'regal', ...(poe2 ? [] : ['alt'])]) }, ...(frameType !== 5 && t.rnd() < 0.6 ? { tip: mods(poe2, { name, typeLine, baseType: baseType || typeLine, frameType }, t) } : {}) }
    }
    const sales = Array.from({ length: r.one([0, 3, 40]) }, (_, i) => sale(i, 12 * 1440)).sort((a, b) => b.at - a.at)
    const listings = Array.from({ length: r.one([0, 4, 30]) }, (_, i) => ({ ...sale(i, 9 * 1440), id: `l${i}` }))
    const doc: any = r.rnd() < 0.15 ? null : { league: 'L', readAt: now, listings, firstSeen: Object.fromEntries(listings.filter(() => r.rnd() < 0.5).map(l => [l.id, l.at - DAY])) }
    const checks: any = r.rnd() < 0.4 ? null : {
      league: 'L', checks: Object.fromEntries(listings.filter(() => r.rnd() < 0.5).map(l => [l.id, { at: now, price: r.rnd() < 0.8 ? l.price : { amount: 7, currency: 'chaos' }, cheaper: r.upto(23), more: r.rnd() < 0.2, rough: r.rnd() < 0.3, total: 50 }])),
      targets: Object.fromEntries(listings.filter(() => r.rnd() < 0.4).map(l => [l.id, { ...r.one([l.price, { amount: 5, currency: 'divine' }, { amount: 30, currency: 'chaos' }, { amount: 2, currency: 'exalted' }]), at: now }]))
    }
    const outs = { sale: sales.filter(() => r.rnd() < 0.2).map(s => s.id), listed: listings.filter(() => r.rnd() < 0.2).map(s => s.id) }
    const time = r.one(['play', 'hub', 'all'] as const)
    const staleDays = r.one([undefined, 1, 5])
    const counted = r.rnd() < 0.7
    const ctx: any = { now, divine, price: (name: string) => name === 'Chaos Orb' ? 1 : name === 'Divine Orb' ? divine : divine ? prices[name] ?? null : null }
    const unit = poe2 ? (c: string) => ({ divine: 'div', chaos: 'c', exalted: 'ex' } as any)[c] ?? c : undefined
    const all: Record<string, any> = poe2
      ? { sales: salesLookup(sales, new Set(outs.sale), unit, () => names) }
      : { 'net-worth': netWorthLookup(glance), 'worth-selling': worthSellingLookup(glance), runs: runsLookup(run, time, board, last), sales: salesLookup(sales, new Set(outs.sale)), listed: listedLookup(doc, sales, staleDays, counted, checks, new Set(outs.listed)) }
    const said = Object.entries(all).flatMap(([id, look]) => QUERIES.map(q => [id, q, look(q, ctx)] as const).filter(x => x[2].length).map(x => [x[0], x[1], ...split(x[2])]))
    const quiet = Object.entries(all).map(([id, look]) => [id, QUERIES.filter(q => !look(q, ctx).length)])
    out.push({ poe2, now, divine, exalt: exalt ?? null, prices: divine ? prices : {}, glance, run, board, last, sales, doc, checks, outs, time, staleDays: staleDays ?? null, counted, said, quiet })
  }
  U.setExaltRate(undefined)
  save('search', out)
})
