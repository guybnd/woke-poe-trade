// What pathofexile.com knows about you, in both apps: one made-up site answers
// both, on one made-up clock. Every call to it, every message to the page,
// every answer and every file is compared. No call leaves the PC.
// node signed.mjs <signed-today.js> <signed> <folder>
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'
import { Side, today, Tally, middle, sleep } from './sides.mjs'

const [todayJs, serve, outDir] = process.argv.slice(2)
const fixtures = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../../../testing/fixtures')
const fixture = (f) => JSON.parse(fs.readFileSync(path.join(fixtures, f), 'utf8'))
const root = path.resolve(outDir)
fs.rmSync(root, { recursive: true, force: true })
const tally = new Tally()
const speed = []
const [SEC, MIN, H, DAY] = [1000, 60_000, 3_600_000, 86_400_000]
const T0 = Date.parse('2026-12-20T06:00:00Z')
const ACCOUNT = 'exile0#1000'
const LEAGUE = 'Mirage HC (PL1)'

// Same values, whatever the order of an object's keys.
const sorted = (v) => Array.isArray(v) ? v.map(sorted) : v && typeof v === 'object' ? Object.fromEntries(Object.keys(v).sort().map(k => [k, sorted(v[k])])) : v

function tree (dir, base = dir) {
  const out = {}
  for (const e of fs.existsSync(dir) ? fs.readdirSync(dir, { withFileTypes: true }).sort((a, b) => a.name < b.name ? -1 : 1) : []) {
    const at = path.join(dir, e.name)
    if (e.isDirectory()) Object.assign(out, tree(at, base))
    else out[path.relative(base, at).replace(/\.broken-\d+$/, '.broken')] = fs.readFileSync(at, 'utf8')
  }
  return out
}

// ---------- the site ----------
const LIMITS = { 'x-rate-limit-rules': 'Account,Ip', 'x-rate-limit-account': '45:60:60,240:240:900', 'x-rate-limit-account-state': '1:60:0,1:240:0', 'x-rate-limit-ip': '60:120:60', 'x-rate-limit-ip-state': '1:120:0', 'x-rate-limit-policy': 'stash-request-limit' }
const TRADE = { 'X-Rate-Limit-Policy': 'trade-search-request-limit', 'X-Rate-Limit-Rules': 'Ip', 'X-Rate-Limit-Ip': '8:10:60,15:60:120,60:300:1800', 'X-Rate-Limit-Ip-State': '1:10:0,1:60:0,1:300:0' }
const page = `<html><head><title>View Profile - Path of Exile - ${ACCOUNT}</title></head></html>`
const template = fixture('poe2-trade2/fetch-stash-unpriced.json').result
const HOURS = { '1hour': 1, '3hours': 3, '12hours': 12, '1day': 24, '3days': 72, '1week': 168, '2weeks': 336, '1month': 720, '2months': 1440 }

function search (stash, q, now) {
  const f = q.query.filters
  const [trade, type, misc] = [f.trade_filters.filters, f.type_filters?.filters ?? {}, f.misc_filters?.filters ?? {}]
  const within = (v, r) => !r || (v != null && v >= r.min && (r.max == null || v <= r.max))
  return stash.filter(i => {
    const c = type.category?.option
    if (c && !(c === i.sub || i.sub.startsWith(`${c}.`))) return false
    const sale = trade.sale_type?.option
    if (!sale ? i.sale !== 'buyout' : sale !== 'any' && sale !== i.sale) return false
    if (type.rarity && type.rarity.option !== i.rarity) return false
    if (trade.indexed && !(i.changed != null && i.changed >= now - HOURS[trade.indexed.option] * H)) return false
    return within(i.price, trade.price) && within(i.ilvl, type.ilvl) && within(i.stack, misc.stack_size)
  })
}

// One site per side, both with the same `world` and the same count of calls.
function answer (world, side, r) {
  const url = new URL(r.url)
  const n = side.calls++
  const cut = world.fail?.(url, n)
  if (cut) return { status: 200, headers: LIMITS, body: '', ...cut }
  const ok = (v, headers = LIMITS) => ({ status: 200, headers, body: typeof v === 'string' ? v : JSON.stringify(v) })
  const p = url.pathname
  if (p === '/my-account') return ok(page)
  if (p.startsWith('/api/trade2/search/')) {
    const found = search(world.stash2, JSON.parse(r.body), side.now ?? T0)
    return ok({ id: `q${n}`, total: found.length, result: found.slice(0, 100).map(i => i.id) }, world.tradeLimits ?? TRADE)
  }
  if (p.startsWith('/api/trade2/fetch/')) {
    return ok({ result: decodeURIComponent(p.slice('/api/trade2/fetch/'.length)).split(',').map(id => {
      const i = world.stash2.find(i => i.id === id)
      const t = template[i.n % template.length]
      return { ...t, id, item: { ...t.item, id, frameType: ['normal', 'magic', 'rare', 'unique'].indexOf(i.rarity), ilvl: i.ilvl, ...(i.stack ? { stackSize: i.stack } : {}) }, listing: { ...t.listing, stash: { name: i.tab, x: i.n % 12, y: 3 }, ...(i.price != null ? { price: { type: '~b/o', amount: i.price, currency: 'exalted' } } : {}) } }
    }) }, { ...TRADE, 'X-Rate-Limit-Ip': '12:4:10,16:12:60', 'X-Rate-Limit-Ip-State': '1:4:0,1:12:0' })
  }
  if (p.includes('/history/')) return ok(world.sales)
  if (p === '/character-window/get-stash-items') {
    const i = Number(url.searchParams.get('tabIndex'))
    const all = url.searchParams.get('tabs') === '1' && !world.noList
    return ok({ numTabs: world.tabs.length, ...(all ? { tabs: world.tabs } : {}), items: world.items[i % world.items.length] })
  }
  if (p.startsWith('/api/stash/')) return ok(p.split('/').length > 5 ? world.section(p.split('/').at(-1)) : world.map)
  if (p.endsWith('/get-characters')) return ok(world.characters)
  if (p.endsWith('/get-items')) return ok(world.gear)
  if (p.endsWith('/get-passive-skills')) return ok(world.tree)
  throw new Error(`nobody asked for ${r.url}`)
}

// ---------- made-up belongings ----------
const list = fixture('stash/tab-list.json')
const dump = fixture('stash/tab-dump.json')
const mapRoot = fixture('stash/map-root.json')
const nightmare = fixture('stash/map-nightmare.json')
const odd = [
  { typeLine: '<<set:MS>><<set:M>><<set:S>>Headhunter', name: '<<set:MS>>Head', frameType: 3, ilvl: 80, explicitMods: ['+1 [Life|to maximum Life]', { description: 'Flagged', flags: { crafted: true } }, { flags: {} }, null, 5], implicitMods: ['x'], enchantMods: [''], corrupted: true, sockets: [{ group: 0, sColour: 'R' }, { group: 0, attr: 'D' }, { group: 1, attr: 'DV' }, {}] },
  { typeLine: 'Empower Support', frameType: 4, properties: [{ name: 'Level', values: [['4 (Max)', 0]] }, { name: 'Quality', values: [['+20%', 1]] }], identified: false },
  { typeLine: 'Empower', frameType: 4 }, { typeLine: 'Map', frameType: 0, properties: [{ name: 'Map Tier', values: [['16', 0]] }], stackSize: 0 },
  { typeLine: '' }, null, 'x', { typeLine: 'Foul', frameType: 10, mutated: true, explicitMods: [] }, { typeLine: 'No frame', stackSize: 2.5, ilvl: 0 }
]
const tab = (n, i, type, more = {}) => ({ n, i, id: `${(0xaa0000001 + i).toString(16).padStart(10, '0')}ffff`, type, colour: { r: i, g: 300, b: -1 }, ...more })
const TABS = [
  ...list.tabs.map((t, i) => ({ ...t, i })), tab('~price 1 chaos', 3, 'PremiumStash'), tab('Maps', 4, 'MapStash'), tab('Uniques', 5, 'UniqueStash'), tab('Folder', 6, 'Folder'),
  tab('$ sell', 7, 'NormalStash', { hidden: true }), tab('', 8, 'FragmentStash', { colour: null }), { n: 'no place' }, null, tab('~prices', 9, 'QuadStash'),
  ...Array.from({ length: 14 }, (_, k) => tab(`More ${k}`, 10 + k, 'EssenceStash'))
]
const gear = {
  character: { name: 'Bossy' },
  items: [
    { inventoryId: 'Helm', frameType: 2, name: '<<set:MS>>Rapture Dome', typeLine: 'Hubris Circlet', baseType: 'Hubris Circlet', ilvl: 86, sockets: [{ group: 0, sColour: 'R' }, { group: 0, attr: 'I' }, { group: 1, attr: 'G' }], properties: [{ name: 'Energy Shield', values: [['300', 1]] }, { name: 'Quality', values: [['+20%', 1]] }], explicitMods: ['+80 to [Life|maximum Life]', { description: 'Crafted one', flags: { crafted: true } }, { description: 'Broken one', flags: { fractured: true } }], craftedMods: ['+10% to Fire'], fracturedMods: ['Old fracture'], enchantMods: ['40% more'], implicitMods: [{ description: 'From another', flags: { vestigial: true } }], influences: { shaper: true, hunter: false, nobody: true }, vestigial: true,
      socketedItems: [{ frameType: 4, socket: 1, typeLine: 'Superior Arc', baseType: 'Arc', properties: [{ name: 'Level', values: [['21 (Max)', 0]] }, { name: 'Quality', values: [['+23%', 1]] }] }, { frameType: 4, socket: 2, typeLine: 'Added Cold', support: true }, { frameType: 4, socket: 9, typeLine: 'Nowhere' }, { frameType: 2, socket: 0, typeLine: 'Abyss Jewel' }] },
    { inventoryId: 'Flask', x: 1, frameType: 1, typeLine: 'Quicksilver Flask of Heat', baseType: 'Quicksilver Flask', utilityMods: ['40% faster\r\nAnd more'], corrupted: true }, { inventoryId: 'Flask', x: 7, frameType: 1, typeLine: 'x' },
    { inventoryId: 'Amulet', frameType: 3, name: 'Eye', typeLine: 'Onyx', properties: [{ name: 'Quality (Resistance Modifiers)', values: [['+20%', 1]] }], duplicated: true, mutatedMods: ['Foul'] },
    { inventoryId: 'Belt', frameType: 0, typeLine: 'Superior Leather Belt', baseType: 'Leather Belt' }, { inventoryId: 'Weapon2', frameType: 99, name: 'New', typeLine: 'Thing' }, { inventoryId: 'MainInventory', frameType: 0, typeLine: 'Scroll' }, null
  ]
}
const treeReply = {
  hashes: [5, '7', 5, 1.5, 'x', 65000], hashes_ex: [70000], mastery_effects: { 200: 12, 100: '55', x: 1 }, character: 3, ascendancy: 1,
  items: [{ x: 2, frameType: 3, name: 'Elegant Hubris', typeLine: 'Timeless Jewel', properties: [{ name: 'Radius', values: [[' Large ', 0]] }], explicitMods: ['Commissioned'] }, { frameType: 2 }]
}
const sale = (id, at, item, price = { amount: 10, currency: 'chaos' }) => ({ time: new Date(at).toISOString().replace('.000Z', '+00:00'), item_id: id, item, price })
const SALES = { result: [
  ...odd.filter(i => i && i.typeLine).map((i, n) => sale(`s${n}`, T0 - n * H, i)),
  ...template.slice(0, 5).map((t, n) => sale(`p${n}`, T0 - n * DAY, t.item, { amount: 1.5 + n, currency: 'divine' })),
  sale('way', T0 - 5 * MIN, { typeLine: 'Waystone (Tier 15)', frameType: 0 }), sale('free', T0, { typeLine: 'x' }, { amount: 0, currency: 'chaos' }), { time: 'nope', item: {} }, null, sale('', T0, { id: 'own', typeLine: 'Own id' })
] }
const SUBS = ['weapon.onemelee', 'weapon.caster', 'armour.helmet', 'armour.boots', 'accessory.ring', 'accessory.amulet', 'gem.supportgem', 'jewel', 'flask.life', 'map.waystone', 'card', 'sanctum.relic', 'currency']
// `count` items, the same every time.
function stash2 (count, make = {}) {
  let seed = 7
  const next = (n) => { seed = (seed * 48271) % 0x7fffffff; return seed % n }
  return Array.from({ length: count }, (_, n) => {
    const sub = SUBS[next(SUBS.length)]
    const sale = ['buyout', 'priced_with_info', 'unpriced', 'unpriced'][next(4)]
    return { id: `id${n}`, n, sub, sale, rarity: ['normal', 'magic', 'rare', 'unique'][next(4)], ilvl: 1 + next(86), tab: `Tab ${n % 5}`, ...(sub === 'currency' ? { stack: 1 + next(400) } : {}), ...(sale !== 'unpriced' ? { price: [0.5, 1, 1, 2.25, 7, 45, 6000][next(7)] } : {}), ...(typeof make === 'function' ? make(n) : make) }
  })
}
const enter = (area) => [`2026/12/20 17:00:00 1 abc [DEBUG Client 1] Generating level 75 area "${area}" with seed 1`]

function world (more = {}) {
  return { tabs: TABS, items: [[...list.items, ...odd], dump.items, odd], map: mapRoot, section: (id) => ({ stash: { ...nightmare.stash, id } }), characters: [{ name: 'Alt', level: 90, league: LEAGUE, class: 'Witch' }, { name: 'Bossy', level: 95, league: 'Standard', class: 'Slayer' }, { name: 5 }], gear, tree: treeReply, sales: SALES, stash2: stash2(260), ...more }
}

// ---------- both apps through the same steps ----------
class Pair {
  constructor (game, name, w) { Object.assign(this, { game, name, world: w, at: T0 }); this.kept = ['today', 'native'].map(n => path.join(root, game, name, n)) }
  async open (put = {}) {
    for (const k of this.kept) {
      fs.mkdirSync(k, { recursive: true })
      for (const [f, v] of Object.entries(put)) { fs.mkdirSync(path.dirname(path.join(k, f)), { recursive: true }); fs.writeFileSync(path.join(k, f), typeof v === 'string' ? v : JSON.stringify(v)) }
    }
    this.sides = [today(todayJs), new Side('native', serve, [])]
    for (const [i, s] of this.sides.entries()) {
      s.calls = 0
      s.hear = (line) => {
        const m = JSON.parse(line)
        s.heard = performance.now()
        if (m.request) {
          s.messages.push({ request: { ...m.request, id: undefined } })
          const reply = answer(this.world, s, m.request)
          s.replied = performance.now()
          const send = () => { s.send({ reply: { took: this.took, ...reply, id: m.request.id } }) }
          if (s.held) s.held.push(send)
          else send()
        } else if (m.settled) s.settled?.()
        else Side.prototype.hear.call(s, line)
      }
      s.send({ start: { kept: this.kept[i], game: this.game, now: this.at } })
      while (!s.messages.some(m => m.name === 'ready')) await sleep(2)
      s.messages = s.messages.filter(m => m.name !== 'ready')
    }
    // The native side does nothing before its first message, so that is part of it.
    await this.step('opens', (s) => s.ask('personal-flag'))
    return this
  }

  // `mixed`: several reads at once, whose messages come in any order.
  // They share the clock, so there a call takes no time.
  // `hold`: the site and the clock wait for the answer. A sync it starts goes
  // on meanwhile, and says when the next one is due: at the same moment here.
  async step (what, act, mixed = false, hold = false) {
    this.took = mixed ? 0 : 50
    const got = await Promise.all(this.sides.map(async (s) => {
      s.now = this.at
      if (hold) { s.held = []; s.send({ hold: true }) }
      const r = await act(s)
      if (hold) {
        const late = s.held
        s.held = null
        s.send({ hold: false })
        for (const send of late) send()
      }
      const over = new Promise(resolve => { s.settled = resolve })
      s.send({ settle: true })
      await over
      await s.quiet(40)
      return { answer: r?.payload ? { ...r.payload, id: 0 } : null, said: s.take() }
    }))
    const area = `${this.game} ${this.name}`
    // Each app's own folder.
    for (const [i, g] of got.entries()) for (const m of g.said) if (m.log) m.log = m.log.replaceAll(this.kept[i], '')
    tally.same(area, `${what}: the answer`, sorted(got[0].answer), sorted(got[1].answer))
    const part = (g, want) => { const l = g.said.filter(want).map(sorted); return mixed ? l.map(x => JSON.stringify(x)).sort() : l }
    for (const [kind, want] of [['calls', m => m.request], ['messages', m => m.name], ['log', m => m.log || m.signOut]]) tally.same(area, `${what}: ${kind}`, part(got[0], want), part(got[1], want))
    return got[0]
  }

  ask (op, args, mixed) { return this.step(`${op} ${JSON.stringify(args ?? null).slice(0, 120)}`, (s) => s.ask(op, args), mixed, op === 'poe2-stash' && args?.read === 'manual') }
  async pass (ms) { this.at += ms; for (const s of this.sides) s.send({ now: this.at }) }
  async lines (area, mixed) { return await this.step(`enters ${area}`, (s) => { s.send({ lines: enter(area) }) }, mixed) }
  files (what) {
    const [a, b] = this.kept.map(k => tree(k))
    const area = `${this.game} ${this.name}: files`
    // Settings that aren't this crate's are left out of its file.
    const mine = (f, v) => f.endsWith('woke-app.json') ? Object.fromEntries(['experimental', 'stashReader', 'stashReaderChosen', 'stashSignedIn', 'poe2StashSync', 'poe2StashExclude', 'poe2StashExcludeChosen'].map(k => [k, JSON.parse(v)[k]])) : f.endsWith('.json') && /^\s*[[{]/.test(v) ? sorted(JSON.parse(v)) : v
    tally.same(area, `${what}: names`, Object.keys(a), Object.keys(b))
    for (const f of Object.keys(a)) if (f in b) tally.same(area, `${what}: ${f}`, mine(f, a[f]), mine(f, b[f]))
  }
  async end () { this.files('at the end'); for (const s of this.sides) await s.end() }
}

const SIGNED = { 'apt-data/woke-app.json': { stashReader: true, stashReaderChosen: true, stashSignedIn: true, poe2StashSync: true, poe2StashExclude: [], poe2StashExcludeChosen: true, other: 1 }, 'woke-personal/account.json': { account: ACCOUNT } }
const once = (n, reply) => (url, at) => at === n ? reply : null
const REFUSALS = {
  'signed out': { status: 401 }, 'sent to the login': { status: 302 }, 'the site says no': { status: 403, body: '{"error":1}' }, "Cloudflare's page": { status: 403, body: ' <!DOCTYPE html>' },
  'slow down': { status: 429, headers: { 'Retry-After': '30' } }, 'slow down, no time': { status: 429, headers: {} }, 'slow down till a date': { status: 429, headers: { 'retry-after': new Date(T0 + 3 * MIN).toUTCString() } },
  down: { status: 503 }, 'no answer': { error: 'net::ERR_FAILED' }, 'not JSON': { body: '<html>' }, 'an empty list': { body: '[]' }, 'code 6': { body: '{"error":{"code":6,"message":"Forbidden"}}' }, 'code 1': { body: '{"error":{"code":1}}' }
}

async function clocked (game) {
  // How long a big answer takes, at a player's size: from the site's reply to
  // the page's answer.
  const heavy = { ...dump.items[0], explicitMods: Array.from({ length: 6 }, (_, k) => `+${k}% to something long enough`) }
  const big = Array.from({ length: 6000 }, (_, k) => ({ ...odd[k % 2 ? 0 : 1], ...(k % 3 ? {} : heavy), id: `b${k}` }))
  const w = world({ tabs: [TABS[0]], items: [big], stash2: stash2(1500), sales: { result: big.slice(0, 5000).map((i, n) => sale(`b${n}`, T0 - n * MIN, i)) } })
  const p = await new Pair(game, 'speed', w).open(SIGNED)
  await p.ask('stash-reader-config', { league: LEAGUE }); await p.ask('stash-tab-choice', { league: LEAGUE, template: 'league' })
  const timed = async (what, op, args, from, wait = 0, times = 9) => {
    const ms = [[], []]
    for (let n = 0; n < times; n++) {
      await p.pass(wait)
      for (const [i, s] of p.sides.entries()) { const r = await s.ask(op, args); ms[i].push(from === 'reply' ? performance.now() - s.replied : r.ms) }
    }
    await sleep(200); for (const s of p.sides) s.take()
    speed.push([game, what, ...ms.map(middle)])
  }
  await timed('reads a tab of 6,000 items', 'stash-reader-read', undefined, 'reply', MIN)
  await timed('shows the saved stash', 'stash-cache', {})
  await timed('reads and merges 5,000 sales', 'trade-history', { league: LEAGUE, read: 'manual' }, 'reply', 4 * H, 5)
  await timed('shows the saved sales', 'trade-history', { league: LEAGUE })
  await timed('character status', 'character-sync', {})
  await p.ask('poe2-stash', { league: LEAGUE, read: 'manual' }); await p.pass(H)
  await timed('shows the PoE 2 stash', 'poe2-stash', { league: LEAGUE })
  await timed('trade allowance', 'trade-allowance', undefined)
  await p.end()
}

for (const game of ['poe1', 'poe2']) {
  console.log(`== ${game}`)
  // Only the times: SPEED=1.
  if (process.env.SPEED) { await clocked(game); continue }
  const own = game === 'poe2' ? 'woke-personal-poe2' : 'woke-personal'
  let p

  // The switches, and nothing asked before signing in.
  for (const [name, put] of Object.entries({
    'first start': {}, 'an old file, off': { 'apt-data/woke-app.json': { stashReader: false } }, 'an old file, on': { 'apt-data/woke-app.json': { stashReader: true, poe2StashExclude: ['card'] } },
    'an old file, off on purpose': { 'apt-data/woke-app.json': { stashReader: false }, 'apt-data/config.json': '{"widgets":[{"wmType": "woke-net-worth"}]}' }, 'a damaged file': { 'apt-data/woke-app.json': '{half' }, 'personal.flag': { 'personal.flag': '' }, 'a saved account': { 'woke-personal/account.json': { account: ACCOUNT } }
  })) {
    p = await new Pair(game, name.replace(/[^\w]+/g, ' ').trim(), world()).open(put)
    await p.ask('personal-flag')
    for (const [op, args] of [['stash-auth-status', {}], ['stash-auth-status', { verify: true }], ['stash-reader-config', { league: LEAGUE, accountName: ' me ' }], ['stash-reader-read'], ['stash-tab-list'], ['trade-history', { read: 'manual' }], ['character-sync', { read: 'now', auto: true, character: ' Bossy ' }], ['poe2-stash', { league: LEAGUE, read: 'manual' }], ['poe2-stash-history', { league: LEAGUE }], ['poe2-sync-exclusions'], ['poe2-stash-sync-pause'], ['trade-allowance']]) await p.ask(op, args)
    await p.lines('HideoutFelled', true)
    for (const args of [{ on: false }, { on: true }, { on: 'x' }]) { await p.ask('personal-set', args); await p.ask('stash-reader-status') }
    await p.ask('experimental-set', { unlocked: true })
    await p.end()
  }

  // Sales.
  p = await new Pair(game, 'sales', world()).open(SIGNED)
  await p.ask('trade-history', { read: 'none' })
  await p.ask('stash-reader-config', { league: LEAGUE })
  for (const read of ['none', 'manual', 'manual', 'auto']) await p.ask('trade-history', { league: LEAGUE, read })
  await p.pass(6 * MIN)
  p.world.sales = { result: [sale('new', T0 + MIN, odd[0]), sale('s0', T0, { ...odd[0], ilvl: 5 }), sale('s0', T0 + 5, odd[0])] }
  await p.ask('trade-history', { league: LEAGUE, read: 'manual' })
  await p.pass(20 * MIN); await p.lines('HideoutFelled', true)
  await p.pass(20 * MIN); await p.lines('HideoutFelled', true)
  p.files('after reads')
  for (const [name, reply] of Object.entries({ ...REFUSALS, 'no such league': { status: 400 } })) {
    await p.pass(4 * H)
    p.world.fail = (url) => url.pathname.includes('history') ? reply : null
    await p.ask('trade-history', { league: 'Standard', read: 'manual' })
    await p.pass(10 * SEC); await p.ask('trade-history', { league: 'Standard', read: 'manual' })
    await p.pass(6 * MIN); await p.ask('trade-history', { league: 'Standard' })
    p.world.fail = null
    await p.ask('stash-auth-status', { verify: true })
    await p.ask('trade-history', { league: 'Standard', read: 'auto' })
    p.files(name)
  }
  p.kept.forEach(k => { fs.rmSync(path.join(k, own, 'sales/Standard.json')); fs.mkdirSync(path.join(k, own, 'sales/Standard.json')) })
  await p.pass(4 * H); await p.ask('trade-history', { league: 'Standard', read: 'manual' })
  p.kept.forEach(k => { fs.rmdirSync(path.join(k, own, 'sales/Standard.json')); fs.writeFileSync(path.join(k, own, 'sales/Standard.json'), '{"version":1,"sales":[') })
  await p.pass(4 * H); await p.ask('trade-history', { league: 'Standard' }); await p.ask('trade-history', { league: 'Standard', read: 'manual' })
  await p.end()

  // Character.
  p = await new Pair(game, 'character', world()).open(SIGNED)
  await p.ask('stash-reader-config', { league: LEAGUE })
  await p.ask('character-sync', {})
  await p.ask('character-sync', { read: 'now' })
  await p.pass(10 * SEC); await p.ask('character-sync', { read: 'now' })
  await p.pass(MIN); await p.ask('character-sync', { read: 'now', character: 'Bossy' })
  p.world.characters = { characters: [{ name: 'A B/ü👋', lastActive: true, level: 1 }] }
  await p.lines('MapBluff'); await p.ask('character-sync', { auto: true }); await p.lines('MapBluff')
  await p.pass(6 * MIN); await p.lines('MapBluff')
  p.world.tree = { hashes: [1], mastery_effects: [(12 << 16) + 100, '131073', -1, 'x'] }
  await p.pass(6 * MIN); await p.lines('1_1_town')
  p.files('after reads')
  for (const [name, reply] of Object.entries(REFUSALS)) for (const n of [0, 1, 2]) {
    await p.pass(H); p.world.fail = once(p.sides[0].calls + n, reply)
    await p.ask('character-sync', { read: 'now' })
    p.world.fail = null
    await p.pass(MIN); await p.ask('character-sync', { read: 'now' })
    await p.ask('stash-auth-status', { verify: true })
    if (n === 2) p.files(name)
  }
  await p.end()
  // Files from older versions, read again from the replies beside them.
  const older = JSON.parse(fs.readFileSync(path.join(p.kept[0], 'woke-character/current.json'), 'utf8'))
  for (const version of [1, 2, 3, 4]) for (const fresh of [true, false]) {
    const q = new Pair(game, `character file ${version} ${fresh ? 'with' : 'without'} its replies`, world())
    const put = { ...SIGNED, 'woke-character/current.json': { ...older, version, readAt: T0, character: { ...older.character, name: 'Bossy' } }, 'woke-character/last-items-reply.json': gear, 'woke-character/last-passives-reply.json': treeReply }
    for (const k of q.kept) for (const [f, v] of Object.entries(put)) { fs.mkdirSync(path.dirname(path.join(k, f)), { recursive: true }); fs.writeFileSync(path.join(k, f), JSON.stringify(v)); if (f.includes('reply')) fs.utimesSync(path.join(k, f), T0 / 1000 + (fresh ? 0 : 60), T0 / 1000 + (fresh ? 0 : 60)) }
    await q.open()
    await q.ask('character-sync', {})
    await q.end()
  }

  // Stash tabs.
  p = await new Pair(game, 'stash', world()).open(SIGNED)
  await p.ask('stash-reader-read')
  await p.ask('stash-tab-list')
  await p.ask('stash-reader-config', { league: LEAGUE })
  await p.ask('stash-reader-read')
  await p.ask('stash-tab-list')
  const pick = (o) => p.ask('stash-tab-choice', { league: LEAGUE, ...o })
  for (const o of [{ template: 'nope' }, { template: 'custom', ids: ['aa01', 5, 'cc03'], set: 'mine' }, { league: 'Other', template: 'league' }]) await pick(o)
  await p.ask('stash-reader-read')
  for (const [op, a] of [['save', { name: ' Mine 👋 ', ids: ['aa01', 'bb02'] }], ['save', { name: 'Two', ids: [] }], ['save', { name: 'x'.repeat(39) + '👋', ids: [] }], ['save', { name: '  ' }], ['delete', { name: 'Two' }], ['save', { name: 'Two', ids: ['bb02'], restoreAt: 0.5 }], ['save', { name: 'Three', ids: ['bb02'], restoreAt: -4 }], ['delete', { name: 'Mine 👋' }], ['delete', {}]]) await p.ask(`stash-tab-set-${op}`, { league: LEAGUE, ...a })
  for (const template of ['reasonable', 'currency', 'league']) { await pick({ template }); await p.pass(20 * MIN); await p.ask('stash-reader-read'); await p.ask('stash-cache', {}); p.files(template) }
  await p.lines('HideoutFelled', true)
  await p.pass(31 * MIN); await p.lines('HideoutFelled', true); await p.ask('stash-cache', { league: LEAGUE })
  await p.pass(31 * MIN); await p.lines('HideoutFelled', true)
  // A map swapped for another keeps the count: read again a day on.
  await p.pass(25 * H); await p.ask('stash-reader-read')
  p.world.noList = true; await p.pass(H); await p.ask('stash-reader-read'); p.world.noList = false
  await p.ask('stash-reader-config', { league: 'Standard' }); await p.ask('stash-reader-config', { league: LEAGUE, accountName: 'x' })
  for (const [name, reply] of Object.entries(REFUSALS)) for (const n of [0, 1, 4, 6]) {
    await p.pass(26 * H); p.world.fail = once(p.sides[0].calls + n, reply)
    await p.ask('stash-reader-read')
    p.world.fail = null
    await p.ask('stash-auth-status', { verify: true })
    p.files(`${name} at call ${n}`)
  }
  for (const [, reply] of Object.entries(REFUSALS)) { await p.pass(H); p.world.fail = once(p.sides[0].calls, reply); await p.ask('stash-tab-list'); p.world.fail = null; await p.ask('stash-auth-status', { verify: true }) }
  // The map tab never read, and refused.
  await p.ask('stash-reader-config', { league: 'Hardcore' }); await p.ask('stash-tab-choice', { league: 'Hardcore', template: 'reasonable' })
  for (const reply of [{ status: 403, body: '{}' }, { status: 429, headers: {} }, { status: 404 }]) { await p.pass(26 * H); p.world.fail = (url) => url.pathname.startsWith('/api/stash') ? reply : null; await p.ask('stash-reader-read'); p.files('map refused') }
  p.world.fail = null
  await p.ask('stash-sign-out'); await p.ask('stash-reader-read')
  await p.end()

  // The PoE 2 stash. In PoE 1 too: only the game log's part is PoE 2's alone.
  const sync = async (area, w, steps = async () => {}, put = {}) => {
    p = await new Pair(game, area, world(w)).open({ ...SIGNED, ...put })
    await p.ask('poe2-stash', {}); await p.ask('poe2-stash', { league: LEAGUE })
    await p.ask('poe2-stash', { league: LEAGUE, read: 'manual' }); await p.ask('poe2-stash', { league: LEAGUE, read: 'manual' })
    p.files('after a sync')
    await steps()
    await p.end()
  }
  const again = async (ms) => { await p.pass(ms); await p.ask('poe2-stash', { league: LEAGUE, read: 'manual' }); await p.ask('poe2-stash', {}); p.files('after another sync') }
  await sync('PoE 2 stash', {}, async () => {
    await again(5 * MIN)
    p.world.stash2 = [...stash2(260).slice(20), ...stash2(300).slice(280)].map((i, n) => n % 9 ? i : { ...i, changed: T0 + 3 * H, stack: i.stack && 5, price: undefined, sale: 'unpriced' })
    await again(4 * H)
    await again(30 * H)
    for (const a of [{ exclude: ['nonunique', 'card', 'x', 'card', 5] }, { category: 'gem', excluded: true }, { category: 'card', excluded: false }, {}]) await p.ask('poe2-sync-exclusions', a)
    await again(2 * H)
    await p.ask('poe2-sync-exclusions', { exclude: [] })
    await again(2 * H)
    for (const minutes of [30, 0, 1e9, 'x']) { await p.ask('poe2-stash-sync-pause', { minutes }); await again(H) }
    await p.ask('poe2-stash-sync-pause', { minutes: 0 })
    for (const area of ['MapBluff', 'G1_town', 'HideoutFelled']) { await p.pass(2 * H); await p.lines(area, true) }
    await p.lines('HideoutFelled', true)
    await p.ask('poe2-stash-sync-set', { on: false }); await p.ask('poe2-stash', { league: LEAGUE }); await p.ask('poe2-stash-history', { league: LEAGUE }); await p.ask('poe2-stash-sync-set', { on: true })
    for (let n = 0; n < 4; n++) await p.ask('poe2-stash-history', { league: LEAGUE, point: { at: T0 - (n % 3) * H, chaos: n, divine: n - 1, byKind: { Currency: 1.5, bad: 'x', ['k'.repeat(301)]: 1 }, counts: { a: n }, units: { a: 1 }, own: ['a', 5], out: [], scope: n ? '' : null, gain: n ? 1 : null, held: n === 1 ? null : { was: 1, now: n } } })
    for (const point of [null, {}, { at: 0, chaos: 1 }, { at: 1, chaos: -1 }, [], { at: 5, chaos: 0, held: { was: 1 }, counts: [] }]) await p.ask('poe2-stash-history', { league: LEAGUE, point })
    await p.ask('poe2-stash-history', {})
  })
  await sync('PoE 2 empty stash', { stash2: [] })
  await sync('PoE 2 small stash', { stash2: [...stash2(9), { ...stash2(1)[0], id: 'odd', sub: 'odd.kind' }] })
  await sync('PoE 2 big stash', { stash2: stash2(1500) }, async () => { await again(H); await again(H) })
  await sync('PoE 2 one price', { stash2: stash2(420, (n) => ({ sub: 'map.waystone', rarity: 'normal', sale: 'buyout', price: n % 2 ? 1 : 3, ilvl: 70 })) })
  await sync('PoE 2 all alike', { stash2: stash2(150, { sub: 'accessory.ring', rarity: 'rare', sale: 'unpriced', price: undefined, ilvl: 80 }) })
  await sync('PoE 2 stacks', { stash2: stash2(700, (n) => ({ sub: 'currency', stack: 1 + n * 7 % 3000 })) }, async () => { await again(3 * H) })
  await sync('PoE 2 uniques only', {}, async () => { await again(3 * H) }, { 'apt-data/woke-app.json': { stashReader: true, stashReaderChosen: true, stashSignedIn: true, poe2StashSync: true } })
  await sync('PoE 2 tight limits', { tradeLimits: { ...TRADE, 'X-Rate-Limit-Ip': '3:300:60', 'X-Rate-Limit-Ip-State': '3:300:0' } }, async () => { await again(H) })
  for (const [name, reply] of Object.entries(REFUSALS)) for (const n of [0, 3, 9]) await sync(`PoE 2 ${name.replace(/[^\w]+/g, ' ')} at ${n}`, { fail: once(n, reply) }, async () => { p.world.fail = null; await again(20 * MIN); await again(2 * H) })
  await sync('PoE 2 unreadable file', {}, async () => {
    const f = (k) => path.join(k, own, 'poe2-stash', fs.readdirSync(path.join(k, own, 'poe2-stash')).find(f => !f.startsWith('_') && !f.includes('history')))
    const at = p.kept.map(f)
    at.forEach(a => { fs.rmSync(a); fs.mkdirSync(a) }); await again(H)
    at.forEach(a => { fs.rmdirSync(a); fs.writeFileSync(a, '{"version":1,') }); await again(H)
    at.forEach(a => { fs.writeFileSync(a, JSON.stringify({ version: 1, account: 'somebody', items: [{ id: 'x' }] })) }); await again(H)
  })
  // Price checks come first, and their replies count.
  p = await new Pair(game, 'price checks', world()).open(SIGNED)
  const trade = async (kind, status, headers, tag) => {
    await p.step(`a ${kind} answered ${status}`, (s) => { s.send({ tradeStarts: true }); s.send({ tradeEnds: { kind, status, headers, tag } }) })
    await p.pass(700); await p.ask('trade-allowance')
  }
  await trade('search', 200, TRADE, 'price-check;Rare belts'); await trade('fetch', 200, { ...TRADE, 'X-Rate-Limit-Ip': '12:4:10,16:12:60', 'X-Rate-Limit-Ip-State': '3:4:0,20:12:7' }, 'price-check;Rare belts')
  await trade('other', 200, TRADE); await trade('search', 429, { 'Retry-After': '9' }, 'other'); await trade('search', 200, {}, 'price-check;Cards'); await trade('fetch', null)
  await p.ask('poe2-stash', { league: LEAGUE, read: 'manual' })
  await p.ask('trade-allowance'); await p.pass(10 * MIN); await p.ask('trade-allowance'); await p.pass(4 * H); await p.ask('trade-allowance')
  await p.step('a price check that never ends', (s) => { s.send({ tradeStarts: true }) })
  await p.ask('poe2-stash', { league: LEAGUE, read: 'manual' })
  await p.end()

  await clocked(game)
}

console.log('\nms (middle of several)                      today    native')
for (const [game, what, a, b] of speed) console.log(`  ${game} ${what.padEnd(36)} ${a.toFixed(2).padStart(8)}  ${b.toFixed(2).padStart(8)}${b > a ? '  SLOWER' : ''}`)
tally.report()
process.exit(tally.bad ? 1 : 0)
