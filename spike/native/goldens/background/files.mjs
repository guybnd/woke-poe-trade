// What the windows save, in both apps with the same requests: every answer,
// and then every file. node files.mjs <today.js> <serve> <folder>
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'
import { Side, today as startToday, Tally, middle, sleep } from './sides.mjs'

const [todayJs, serve, outDir] = process.argv.slice(2)
const fixtures = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../../../testing/fixtures')
const covens = JSON.parse(fs.readFileSync(path.join(fixtures, 'market/covens-currency-snapshots.json'), 'utf8'))
const root = path.resolve(outDir)
fs.rmSync(root, { recursive: true, force: true })
const tally = new Tally()
const speed = []
const win = process.platform === 'win32'
const [H, DAY] = [3_600_000, 86_400_000]

// Every file under a folder: its name and what is in it.
function tree (dir, base = dir) {
  const out = {}
  for (const e of fs.existsSync(dir) ? fs.readdirSync(dir, { withFileTypes: true }).sort((a, b) => a.name < b.name ? -1 : 1) : []) {
    const at = path.join(dir, e.name)
    if (e.isDirectory()) Object.assign(out, tree(at, base))
    // The time a file was set aside, and the one written in the mark, differ.
    else out[path.relative(base, at).replace(/\.broken-\d+$/, '.broken')] = e.name.startsWith('imported') ? 'a time' : fs.readFileSync(at, 'utf8')
  }
  return out
}

for (const game of ['poe1', 'poe2']) {
  console.log(`== ${game}`)
  const dir = path.join(root, game)
  const kept = ['today', 'native'].map(n => path.join(dir, n))
  let sides
  const open = async () => {
    sides = [startToday(todayJs), new Side('native', serve, [])]
    for (const [i, s] of sides.entries()) { fs.mkdirSync(kept[i], { recursive: true }); await s.start(kept[i], game) }
  }
  const close = async () => { for (const s of sides) await s.end() }
  const store = (name) => game === 'poe2' ? `${name}-poe2` : name
  const each = (fn) => { kept.forEach((k, i) => fn(k, i)) }
  const files = (area, what) => {
    const [a, b] = kept.map(k => tree(k))
    tally.same(`${game} ${area}: the files`, `${what}: names`, Object.keys(a), Object.keys(b))
    for (const f of Object.keys(a)) if (f in b) tally.same(`${game} ${area}: the files`, `${what}: ${f}`, a[f], b[f])
  }
  let answers
  const ask = async (area, op, args, times = 1) => {
    const ms = [[], []]
    let got
    for (let n = 0; n < times; n++) {
      got = []
      for (const [k, s] of sides.entries()) {
        const r = await s.ask(op, typeof args === 'function' ? args(n) : args)
        // A path in a folder of its own.
        if (typeof r.payload.data === 'string') r.payload.data = path.relative(kept[k], r.payload.data)
        if (r.payload.error) r.payload.error = r.payload.error.replaceAll(kept[k], '')
        got.push({ ...r.payload, id: 0 })
        ms[k].push(r.ms)
      }
    }
    tally.same(`${game} ${area}`, `${op} ${JSON.stringify(typeof args === 'function' ? args(0) : args)?.slice(0, 200)}`, ...got)
    if (times > 1) speed.push([game, area, middle(ms[0]), middle(ms[1])])
    else if (area.startsWith('first')) speed.push([game, area, ms[0][0], ms[1][0]])
    answers = got
    return got[0].data
  }

  const odd = ['Ünïcödé 👋 "q" \\ \n\t\u2028 \u0007', 'half \ud83d', 'a\u0000b']
  const trade = (i, more) => ({ id: `t${i}`, league: ['Mirage', 'Standard'][i % 2], at: 1.7e12 + i, price: { amount: i / 3, currency: 'divine' }, item: odd[0], ...more })
  const now = Date.now()
  // SPEED=1: only the times.
  if (!process.env.SPEED) {
    await open()
    // Sessions and Stacked Deck sessions.
    const session = (i, more = {}) => ({ id: `s-${i}`, league: ['Mirage', 'Mirage HC', 'Standard', 'Mirage SSF (PL1/2)'][i % 4], startedAt: 1.7e12 + i * 1000.5, chaos: i / 7, big: 1e21 * i, small: 1e-7 * i, none: null, maps: Array.from({ length: i % 5 }, (_, k) => ({ name: `Strand ${k}`, tier: 16, deaths: k, 10: 'ten', 2: 'two' })), note: odd[i % 2], ...more })
    for (const kind of ['sessions', 'deck-sessions']) {
      await ask(kind, `${kind}-list`, {})
      for (let i = 0; i < 24; i++) await ask(kind, `${kind}-save`, { session: session(i) })
      await ask(kind, `${kind}-list`, {})
      await ask(kind, `${kind}-save`, { session: session(3, { league: 'Standard', note: 'moved' }) })
      await ask(kind, `${kind}-save`, { session: session(3, { league: 'Standard', note: 'again' }) })
      for (const s of [{ league: 'x' }, { id: '', league: 'x' }, { id: 5 }, { id: '../../up', league: '../..' }, { id: 'no league' }, { id: '..', league: '..' }, { id: 'é'.repeat(90), league: 'L'.repeat(100) }]) await ask(kind, `${kind}-save`, { session: s })
      for (const id of ['s-1', 's-1', 'nobody', '', null]) await ask(kind, `${kind}-delete`, { id })
      await ask(kind, `${kind}-list`, {})
    }
    await ask('sessions', 'sessions-save-many', { sessions: [session(2, { note: 'not again' }), session(40), session(41), session(41, { note: 'twice' })] })
    await ask('sessions', 'sessions-save-many', { sessions: [] })
    await ask('sessions', 'sessions-save-many', {})
    await ask('sessions', 'sessions-list', {})
    for (const rows of [undefined, [], [{ map: 'Maelström', drops: '1x "Doppelgänger" Guise, more', n: 1.5, yes: true, none: null, list: [1, null, 'a'], o: {} }, { map: 'line\nbreak', n: 1e-7 }, { map: 1e21, more: 1 }]]) {
      await ask('sessions', 'sessions-export', { rows })
      files('sessions', 'after a CSV')
    }

    // Trades, offers, deaths.
    await ask('trades', 'trades-list', {})
    for (let i = 0; i < 12; i++) await ask('trades', 'trades-add', { trade: trade(i) })
    await ask('trades', 'trades-add', { trade: trade(4, { price: null }) })
    for (const t of [null, {}, { id: 3 }, { id: 'lone' }]) await ask('trades', 'trades-add', { trade: t })
    for (const a of [{ id: 't2', league: 'Mirage' }, { id: 't2', league: 'Mirage' }, { id: 't3', league: 'Mirage' }, { id: 't5' }]) await ask('trades', 'trades-delete', a)
    await ask('trades', 'trades-list', {})
    for (let i = 0; i < 5; i++) await ask('offers', 'offer-history-add', { offer: trade(i) })
    for (const o of [trade(2, { note: 'newer' }), null, { id: 1 }]) await ask('offers', 'offer-history-add', { offer: o })
    for (const id of ['t0', 't0', 'x']) await ask('offers', 'offer-history-delete', { id })
    await ask('offers', 'offer-history-list', {})
    await ask('deaths', 'death-recap-read', {})
    for (const d of [{ deaths: [{ at: 1, zone: 'Strand', by: odd[0] }], runs: [{ mods: ['a'] }] }, { deaths: [], runs: [] }, { deaths: null, runs: [] }, { deaths: [1.5, 1e21], runs: [null] }]) await ask('deaths', 'death-recap-write', d)
    await ask('deaths', 'death-recap-read', {})
    files('trades, offers, deaths', 'all of them')

    // Files damaged by hand, with other things in them, and held by another program.
    await close()
    const spoil = (name, text) => each(k => { const f = path.join(k, name); fs.mkdirSync(path.dirname(f), { recursive: true }); fs.writeFileSync(f, text) })
    spoil(`${store('woke-trades')}/Mirage.json`, '[{"id":"a"')
    spoil(`${store('woke-trades')}/Odd.json`, '[null,1,{"id":5},{"id":"fine","x":"\\ud83d"},"text",[]]')
    spoil(`${store('woke-trades')}/Object.json`, '{"id":"x"}')
    spoil(`${store('woke-trades')}/readme.txt`, 'x')
    spoil(`${store('woke-offer-history')}/offers.json`, '')
    spoil(`${store('woke-death-recap')}/deaths.json`, '{"deaths":5,"runs":[1]}')
    spoil(`${store('woke-sessions')}/Mirage/broken.json`, '{"id":')
    spoil(`${store('woke-sessions')}/Mirage/other.json`, '{"id":"s-0","league":"Mirage","copy":true}')
    spoil(`${store('woke-sessions')}/Mirage/list.json`, '[1]')
    spoil(`${store('woke-sessions')}/Mirage/null.json`, 'null')
    spoil(`${store('woke-sessions')}/Mirage/half.json`, '{"id":"half","t":"\\ud83d"}')
    spoil(`${store('woke-sessions')}/Mirage/spaced.json`, ' { "id" : "spaced" , "league" : "Mirage" } \n')
    if (!win) each(k => fs.chmodSync(path.join(k, store('woke-sessions'), 'Mirage', 's-4.json'), 0))
    await open()
    await ask('damaged files', 'sessions-list', {})
    if (!win) {
      each(k => fs.chmodSync(path.join(k, store('woke-sessions'), 'Mirage', 's-4.json'), 0o644))
      await ask('damaged files', 'sessions-list', {})
      each(k => fs.chmodSync(path.join(k, store('woke-trades'), 'Standard.json'), 0))
      await ask('damaged files', 'trades-list', {})
      // Nothing is saved over a file that can't be read, and both say why.
      const fails = async (why, op, args) => {
        await ask('damaged files', op, args)
        tally.same(`${game} damaged files`, why, false, answers[0].ok)
      }
      const at = (k) => path.join(k, store('woke-trades'), 'Standard.json')
      await fails('a file it may not read', 'trades-add', { trade: trade(1) })
      each(k => fs.chmodSync(at(k), 0o644))
      each(k => { fs.renameSync(at(k), `${at(k)}.kept`); fs.mkdirSync(at(k)) })
      await fails('a folder where the file was', 'trades-add', { trade: trade(1) })
      each(k => { fs.rmdirSync(at(k)); fs.renameSync(`${at(k)}.kept`, at(k)) })
      each(k => fs.chmodSync(path.dirname(at(k)), 0o555))
      await fails('a folder it may not write', 'trades-add', { trade: trade(1) })
      each(k => fs.chmodSync(path.dirname(at(k)), 0o755))
    }
    await ask('damaged files', 'trades-list', {})
    await ask('damaged files', 'trades-add', { trade: trade(20) })
    await ask('damaged files', 'trades-list', {})
    await ask('damaged files', 'offer-history-list', {})
    await ask('damaged files', 'death-recap-read', {})
    await ask('damaged files', 'sessions-delete', { id: 's-0' })
    await ask('damaged files', 'sessions-save', { session: session(8, { league: 'Else' }) })
    files('damaged files', 'after them')

    // Prices: the app's own snapshots of Covens, then a league's worth of days.
    const real = covens.snapshots
    await ask('prices', 'market-import-status', null)
    const shift = Math.floor((now - real[real.length - 1].ts) / 1000) * 1000 - 5 * 60_000
    for (const s of real) for (let n = 0; n < 2; n++) await ask('prices', 'market-save', { snapshot: { league: 'Covens', ...s, ts: s.ts + shift + n * 60_000 } })
    const small = (ts, chaos, more = {}) => ({ league: 'Small', ts, divine: 200.5, items: [{ type: 'Currency', name: 'Chaos Orb', variant: '', chaos: 1, d1: 1, d7: 2 }, { type: 'Currency', name: 'Exalted Orb', variant: '', chaos, sparkline: [1, null] }, { type: 'UniqueArmour', name: 'Shavronne\'s "Wrappings"', variant: '6L', chaos: 900 }, { type: 'UniqueArmour', name: 'Shavronne\'s "Wrappings"', variant: '', chaos: 0 }, { type: 'Odd', name: 'No price', variant: null, chaos: null }, { name: 'No type' }], ...more })
    const base = now - 5 * DAY
    for (let i = 0; i < 40; i++) await ask('prices', 'market-save', { snapshot: small(base + i * 3 * H, 5 + Math.floor(i / 3) * 0.37) })
    await ask('prices', 'market-save', { snapshot: small(base + 121 * H, 5), daily: [{ league: 'Small', date: '2026-01-02', type: 'Currency', name: 'Old', variant: '', chaos: 3 }, { league: 'Small', date: '2026-01-02', type: 'Currency', name: 'Old', variant: '', chaos: 4 }] })
    await ask('prices', 'market-save', { snapshot: { ...small(base, 5), league: '' } })
    files('prices', 'after saving')
    const days = [...new Set(Array.from({ length: 40 }, (_, i) => new Date(base + i * 3 * H).toISOString().slice(0, 10)))]
    const looks = async () => {
      for (const league of ['Covens', 'Small', 'Never', '', null]) {
        for (const count of [undefined, 0, 1, 2.5, 'x', 100]) await ask('prices', 'market-latest', { league, count })
        for (const ts of [now, now - 6 * H, now - DAY, 0, 'x', null]) await ask('prices', 'market-at', { league, ts })
        for (const date of [...days, '2026-01-02', 'none', undefined]) await ask('prices', 'market-daily-date', { league, date })
        await ask('prices', 'market-daily-all', { league })
        for (const [type, name, variant] of [['Currency', 'Exalted Orb', ''], ['UniqueArmour', 'Shavronne\'s "Wrappings"', '6L'], ['UniqueArmour', 'Shavronne\'s "Wrappings"', ''], ['Currency', 'Accelerating Catalyst', ''], ['Currency', 'Nothing', ''], ['UniqueArmour', 'Exalted Orb', '']]) await ask('prices', 'market-daily-item', { league, type, name, variant })
        for (const names of [['Exalted Orb', 'Chaos Orb'], ['Shavronne\'s "Wrappings"'], [], null, ['No type', 'No price', 'Divine Orb']]) for (const n of [14, 1, 0, 'x', 1000]) for (const before of [days[3], days[days.length - 1], 'x']) await ask('prices', 'market-daily-prices', { league, names, days: n, before })
      }
    }
    await looks()
    // Lines over the last hours depend on the minute, so both are asked at once.
    for (const league of ['Covens', 'Small', 'Never']) for (const type of ['Currency', 'UniqueArmour', 'x']) for (const span of [3 * H, 6 * H, 12 * H, 24 * H, 48 * H, 0, 'x']) for (const more of [{}, { names: ['Divine Orb', 'Exalted Orb'] }, { names: [], points: 5 }, { points: 1 }]) {
      const [a, b] = await Promise.all(sides.map(s => s.ask('market-series', { league, type, span, ...more })))
      tally.same(`${game} price lines`, JSON.stringify({ league, type, span, ...more }), { ...a.payload, id: 0 }, { ...b.payload, id: 0 })
    }
    await ask('prices', 'market-import', { daily: [{ league: 'Small', date: days[1], type: 'Currency', name: 'Exalted Orb', variant: '', chaos: 1 }, { league: 'Small', date: days[1], type: 'Currency', name: 'New', variant: '', chaos: 1 }, { league: 'Other', date: '2025-01-01', type: 'a', name: 'b', variant: 'c' }], snapshots: [small(base, 99), small(base - H, 98)] })
    await ask('prices', 'market-import-done', null)
    await ask('prices', 'market-import-status', null)
    await looks()
    files('prices', 'after an import')
    // The day rows were known when these came in.
    await ask('prices', 'market-save', { snapshot: small(now, 77) })
    await looks()
    for (const s of sides) s.send({ trim: now + 2 * DAY })
    while (!sides.every(s => s.messages.some(m => m.name === 'trimmed'))) await sleep(20)
    tally.same(`${game} prices`, 'how many old ones go', ...sides.map(s => s.take()))
    files('prices', 'after old ones go')

    // Each app on the other's files.
    await close()
    const swap = path.join(dir, 'swap')
    fs.renameSync(kept[0], swap); fs.renameSync(kept[1], kept[0]); fs.renameSync(swap, kept[1])
    await open()
    for (const op of ['sessions-list', 'deck-sessions-list', 'trades-list', 'offer-history-list', 'death-recap-read']) await ask('on the other app\'s files', op, {})
    await looks()
    await close()
  }

  // The clock, at the size a player has: 600 sessions, 2,000 trades, 45 days of
  // 12,000 prices and three days of snapshots.
  each(k => fs.rmSync(k, { recursive: true, force: true }))
  const mapOf = (k) => ({ name: 'Strand Map', tier: 16, at: 1.7e12 + k, secs: 143.27, deaths: 0, drops: [{ name: 'Divine Orb', n: 1, chaos: 143.6 }, { name: 'Scarab', n: 3, chaos: 12.5 }], mods: ['Players are Cursed with Vulnerability', 'Monsters deal 90% extra Physical Damage as Fire'] })
  const items = (seed) => Array.from({ length: 12_000 }, (_, i) => ({ type: `Type${i % 25}`, name: `Some Item Name ${i >> 1}`, variant: i % 2 ? '20/20' : '', chaos: Math.round((1 + ((i * 7919 + seed * 104729) % 9973) / 13) * 100) / 100, divine: 0.01, listings: i % 90, d1: 1.5, d7: -2 }))
  const today = new Date(now).toISOString().slice(0, 10)
  const last = Date.parse(`${today}T00:00:00Z`)
  const dayTexts = Array.from({ length: 45 }, (_, d) => { const date = new Date(last - d * DAY).toISOString().slice(0, 10); return [date, JSON.stringify(items(d).map(({ d1, d7, ...it }) => ({ league: 'Mirage', date, divine: 143.6, ts: last - d * DAY, ...it })))] })
  const snapTexts = Array.from({ length: 144 }, (_, n) => { const ts = now - 60_000 - n * H / 2; return [ts, JSON.stringify({ league: 'Mirage', ts, divine: 143.6, items: items(n) })] })
  each(k => {
    const put = (name, text) => { const f = path.join(k, name); fs.mkdirSync(path.dirname(f), { recursive: true }); fs.writeFileSync(f, text) }
    for (let i = 0; i < 600; i++) put(`${store('woke-sessions')}/Mirage/s${i}.json`, JSON.stringify({ id: `s${i}`, league: 'Mirage', maps: Array.from({ length: 20 }, (_, m) => mapOf(m)) }))
    put(`${store('woke-trades')}/Mirage.json`, JSON.stringify(Array.from({ length: 2000 }, (_, i) => trade(i))))
    put(`${store('woke-death-recap')}/deaths.json`, JSON.stringify({ deaths: Array.from({ length: 500 }, (_, i) => mapOf(i)), runs: Array.from({ length: 500 }, (_, i) => mapOf(i)) }))
    for (const [date, text] of dayTexts) put(`${store('woke-market')}/Mirage/daily/${date}.json`, text)
    for (const [ts, text] of snapTexts) put(`${store('woke-market')}/Mirage/snapshots/${ts}.json`, text)
  })
  await open()
  const recaps = { deaths: Array.from({ length: 500 }, (_, i) => mapOf(i)), runs: Array.from({ length: 500 }, (_, i) => mapOf(i)) }
  await ask('first list of 600 sessions', 'sessions-list', {})
  await ask('600 sessions again', 'sessions-list', {}, 9)
  await ask('save a session', 'sessions-save', (n) => ({ session: { id: `new${n}`, league: 'Mirage', maps: [mapOf(n)] } }), 9)
  await ask('list 2,000 trades', 'trades-list', {}, 9)
  await ask('add a trade', 'trades-add', (n) => ({ trade: trade(9000 + n) }), 9)
  await ask('read the deaths', 'death-recap-read', {}, 9)
  await ask('save the deaths', 'death-recap-write', recaps, 9)
  const names = Array.from({ length: 60 }, (_, i) => `Some Item Name ${i * 90}`)
  await ask('first prices of 60 items over 14 days', 'market-daily-prices', { league: 'Mirage', names, days: 14, before: today })
  await ask('prices of 60 items over 14 days, again', 'market-daily-prices', { league: 'Mirage', names, days: 14, before: today }, 9)
  await ask('first history of an item, 45 days', 'market-daily-item', { league: 'Mirage', type: 'Type4', name: 'Some Item Name 2', variant: '' })
  await ask('history of an item, again', 'market-daily-item', { league: 'Mirage', type: 'Type4', name: 'Some Item Name 2', variant: '' }, 15)
  // Today looks through a day's rows from the first: that one is near the start.
  await ask('history of other items', 'market-daily-item', (n) => ({ league: 'Mirage', type: `Type${(9000 + n * 200) % 25}`, name: `Some Item Name ${4500 + n * 100}`, variant: '' }), 15)
  await ask('prices of 60 items, history open', 'market-daily-prices', { league: 'Mirage', names, days: 14, before: today }, 9)
  await ask('all prices of a day', 'market-daily-date', { league: 'Mirage', date: dayTexts[3][0] }, 9)
  await ask('all prices at a time', 'market-at', { league: 'Mirage', ts: now - 6 * H }, 9)
  for (const [area, times] of [['first line of a category, 6 hours', 1], ['line of a category, again', 15]]) await ask(area, 'market-series', { league: 'Mirage', type: 'Type4', span: 6 * H }, times)
  await ask('save new prices', 'market-save', (n) => ({ snapshot: { league: 'Mirage', ts: now + n * 1000, divine: 143.6 + n, items: items(500 + n) } }), 5)
  await ask('save the same prices', 'market-save', (n) => ({ snapshot: { league: 'Mirage', ts: now + 60_000 + n * 1000, divine: 143.6 + 4, items: items(504) } }), 5)
  if (!win) for (const s of sides) console.log(`  memory after that, ${s.name}: ${Math.round(Number(/VmRSS:\s+(\d+)/.exec(fs.readFileSync(`/proc/${s.proc.pid}/status`, 'utf8'))[1]) / 1024)} MB`)
  await close()
  fs.rmSync(dir, { recursive: true, force: true })
}

console.log('\nms (middle of several, or the first)                 today    native')
for (const [game, what, a, b] of speed) console.log(`  ${game} ${what.padEnd(42)} ${a.toFixed(2).padStart(8)}  ${b.toFixed(2).padStart(8)}${b > a ? '  SLOWER' : ''}`)
tally.report()
process.exit(tally.bad ? 1 : 0)
