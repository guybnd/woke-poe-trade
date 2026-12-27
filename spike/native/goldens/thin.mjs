// Cuts the recorded files down to the fewest cases that still have every kind of thing in them, small
// cases first: `node goldens/thin.mjs [file…]`, all of them without a name. Run it after making one of
// them again. A case that goes said nothing that another one kept doesn't say too.
import fs from 'node:fs'
import path from 'node:path'
import zlib from 'node:zlib'

const here = import.meta.dirname

/** What there is in each case: every key by its way down, with what stands there when that is one of a few things. */
function told (cases, few = 5, deep = 4) {
  const words = new Map(); const all = cases.map(() => [])
  const see = (n, at, v) => {
    const w = words.get(at) ?? words.set(at, new Set()).get(at)
    if (w.size <= few) w.add(v)
    all[n].push([at, v])
  }
  const go = (n, v, at, d) => {
    if (d > deep) return
    if (v === null || typeof v !== 'object') return see(n, at, typeof v === 'number' ? Math.sign(v) : typeof v === 'string' && v.length > 40 ? '' : v)
    if (Array.isArray(v)) {
      see(n, at, v.length > 0)
      // A row of its own things ([name, count, ...]) by place, a list all alike.
      const row = v.length < 16 && v.some(x => x === null || typeof x !== 'object') && !v.every(x => typeof x === typeof v[0] && !Array.isArray(x))
      return v.forEach((x, i) => go(n, x, `${at}.${row ? i : ''}`, d + 1))
    }
    const names = Object.keys(v)
    const map = names.length > 40 || names.some(k => !/^\w{1,20}$/.test(k))
    for (const k of names) go(n, v[k], `${at}.${map ? '*' : k}`, d + 1)
  }
  cases.forEach((v, n) => go(n, v, '', 0))
  return all.map(l => l.map(([at, v]) => words.get(at).size > few ? at : `${at}=${v}`))
}
/** The fewest cases with every kind in them `times` times, or as often as there is one. */
function cover (kinds, sizes, times = 1) {
  const left = new Map(); const got = new Set()
  const own = kinds.map(k => [...new Set(k)])
  for (const k of own.flat()) left.set(k, Math.min(times, (left.get(k) ?? 0) + 1))
  for (;;) {
    let best = -1; let most = 0
    own.forEach((k, i) => {
      if (got.has(i)) return
      const worth = k.filter(x => left.get(x) > 0).length / Math.sqrt(sizes[i])
      if (worth > most) { most = worth; best = i }
    })
    if (best < 0) return got
    got.add(best)
    for (const k of own[best]) left.set(k, left.get(k) - 1)
  }
}
/** Those of a list that have every kind in them, in their own order; `least`: with others up to that many. */
function some (cases, { kinds = told(cases), times = 1, size = 200, least = 0 } = {}) {
  const got = cover(kinds, cases.map(v => JSON.stringify(v).length + size), times)
  for (let i = 0; i < cases.length && got.size < least; i++) got.add(i * 7919 % cases.length)
  return cases.filter((_, i) => got.has(i))
}
/** Each group of the cases by itself. */
function each (cases, of, pick) {
  const groups = new Map()
  for (const v of cases) (groups.get(of(v)) ?? groups.set(of(v), []).get(of(v))).push(v)
  const kept = new Set([...groups].flatMap(([name, l]) => pick(l, name)))
  return cases.filter(v => kept.has(v))
}
const line = (text, what) => text.match(new RegExp(`^${what}: (.*)`, 'm'))?.[1]

/** An item's first six presses and edits; in a few all of them, for what only comes later. */
function craft ([first, ...items]) {
  const of = (v, n) => v.none ? [v.none] : [
    `${line(v.text, 'Item Class')} ${line(v.text, 'Rarity') === 'Unique'}`, line(v.text, 'Rarity'),
    ...['Corrupted', 'Mirrored', 'Fractured', '(rune)', '(enchant)', '(implicit)', '(crafted)', '(desecrated)', '(fractured)', 'Veiled', 'Synthesised', 'Quality: ', 'Sockets: '].filter(w => v.text.includes(w)),
    ...v.steps.slice(0, n).flatMap(([op, held, sum]) => [
      `${op[0]} ${op[0] === 'mod' || op[0] === 'add' || op[0] === 'emotion' ? op[3] : op[0] === 'press' || op[0] === 'reset' || op[0] === 'rarity' ? op[2] : ''}`,
      `${op[0]} ${sum ? 'takes' : 'refuses'}`,
      ...(op[0] === 'press' ? op[3] : []),
      ...(Array.isArray(held) ? [`held ${typeof held[0] === 'string' ? held[0] : 'essence'}`, ...(held[1] ?? []).map(o => `held ${o}`)] : []),
    ]),
  ]
  const cut = v => v.none ? v : { ...v, steps: v.steps.slice(0, 6) }
  const short = new Set(some(items, { kinds: items.map(v => of(v, 6)) }))
  const seen = new Set([...short].flatMap(v => of(v, 6)))
  const long = new Set(some(items, { kinds: items.map(v => of(v, 99).filter(k => !seen.has(k))) }))
  return [first, ...items.filter(v => short.has(v) || long.has(v)).map(v => long.has(v) ? v : cut(v))]
}

/** Every kind of item, row, mark and press of the price check. */
function price (cases) {
  const fields = (v, at = '', d = 0) => v && typeof v === 'object' && !Array.isArray(v) && d < 6 ? Object.entries(v).flatMap(([k, x]) => fields(x, `${at}.${k}`, d + 1)) : [`body${at}`]
  const word = v => typeof v === 'string' && v.length < 20 ? v.replace(/[\d.]+/g, '#') : v ? 'some' : 'none'
  const kinds = cases.map(v => {
    const panels = v.panels ?? {}
    return [
      `class ${line(v.text, 'Item Class')}`, `rarity ${line(v.text, 'Rarity')}`, `panels ${Object.keys(panels)}`, `bent ${v.bent?.length > 0}`,
      ...v.leagues.flatMap(l => !l.presets ? ['no presets'] : [`opens ${l.active}`, `bulk ${l.bulk ? !!l.bulk.map : 'none'}`, ...l.presets.flatMap(p => [`preset ${p.id}`, ...fields(p.body), ...p.stats.map(s => {
        const f = s.group ? s.meta : s
        return `row ${[s.group, f.tag, f.fold, f.origin, f.hidden, !!f.roll]}`
      })])]),
      ...Object.values(panels).flatMap(p => [
        ...(p.actions ?? []).map(a => `press ${a.do[0]} ${a.do.slice(2).map(x => word(String(x)))}`),
        ...(p.looks ?? []).filter(Boolean).flatMap(l => [`look ${l.look?.kind}`, ...Object.keys(l).filter(k => k !== 'label').map(k => `look ${k} ${word(l[k])}`)]),
        ...(p.list?.chips ?? []).map(c => `chip ${c.kind}`), ...Object.keys(p.list?.header ?? {}).map(k => `header ${k}`),
        ...Object.entries(p.scope ?? {}).map(([k, x]) => `scope ${k} ${word(x)}`),
      ]),
    ]
  })
  return some(cases, { kinds, size: 5000 })
}
/** Bases with no unique, one and many, and how many of them an influence leaves. */
function unid (cases) {
  const many = l => Math.min(l.length, 2)
  const own = cases.filter(v => v.kind === 'unid')
  return some(own, { kinds: own.map(({ answer: [all, ...fits] }) => fits.map((l, i) => `${i} ${many(all)} ${many(l)} ${l.length < all.length}`)), times: 3 })
}
/** Told by its keys, and by these words of its own. */
const by = (cases, own, few, deep) => ({ kinds: told(cases, few, deep).map((k, i) => [...k, ...own(cases[i])]) })
/** What can be added to a search, on each kind of thing that has mods of its own. */
const add = cases => some(cases, by(cases, v => [`class ${['Amulets', 'Jewels', 'Body Armours', 'Bows', 'Two Hand Swords', 'Tablet', 'Charms', 'Utility Flasks'].find(c => c === line(v.text, 'Item Class'))}`, ...v.asked.map(a => `${a.kind} ${a.one?.length > 0}`)]))
/** Whispers in every form and of every kind of thing, sessions with every kind of step and answer; the rest as it was. */
const trades = cases => each(cases, v => v.kind, (l, kind) => {
  const start = s => s?.replace(/(\.? \(|\.? in |\.? 4c\?).*/, '')
  if (kind === 'body') return some(l, by(l, v => [`${v.game} ${v.dir} ${!!v.asked?.price} ${v.asked?.tab?.name} ${v.asked?.note} ${v.asked?.bulk}`, `${v.game} ${start(v.asked?.item)}`, start(v.asked?.price?.currency)]))
  if (kind !== 'session') return l
  return some(l, { times: 2, kinds: l.map(v => v.steps.flatMap(s => [
    `${v.game} ${Object.keys(s).filter(k => k !== 'after')} ${s.say} ${!!s.added} ${!!s.finished} ${!!s.record} ${s.lost}`.replace(/\d+/g, '#'),
    ...s.after.offers.flatMap(o => [`${v.game} ${o.dir} ${o.states}`, `${v.game} ${o.closed} ${o.offline} ${o.inArea} ${o.keep}`]),
  ])) })
})
const runs = cases => each(cases, v => v.k, (l, k) => {
  if (k === 'words' || k === 'past') return l
  return some(l, k === 'dock' ? { least: 12 } : k === 'run' ? by(l, v => [...v.summary.tips.map(t => `tip ${t.id}`), ...v.outside.held.map(h => `carried ${h[4]}`)]) : undefined)
})
/** What the stash is worth: every reason a price is held for. */
const worth = cases => some(cases, { kinds: cases.map(reads => reads.flatMap(v => [
  `${Object.keys(v).filter(k => v[k])}`, ...v.lines.map(l => `held ${l[16]}`), ...v.lines.map(l => `mine ${l[12]} let go ${!!l[18]}`),
  ...[...v.lines, ...v.none, ...v.left].map(l => `${l[3]} ${l[14]} ${!!l[10]} ${!!l[13]}`),
])) })
const row = (text, name) => text ? JSON.parse(text).overviews.flatMap(o => o.lines).find(l => l.name === name) : undefined
/** Sales in every currency, some while a divine had no price (one below a chaos is none). */
const sales = cases => some(cases, by(cases, v => {
  const divine = row(v.text, 'Divine Orb')?.chaos >= 1
  return [`${v.poe2} ${divine}`, ...v.list.map(s => `${v.poe2} ${s[1] === null} ${divine || s[2] === 'chaos'}`), ...v.list.map(s => `${v.poe2} ${s[2]} ${s[1] === null}`), `${v.poe2} ${v.sales.length > v.list.length}`, `${v.poe2} ${Object.keys(v.docs)}`.replace(/ \d+/g, '')]
}))
const searched = cases => some(cases, by(cases, v => v.said.map(x => `${v.poe2} ${x[0]} ${x[2].length > 0} ${x[3].some(Boolean)}`)))
/** Movers' cards: with what they show, what has no price, and an exalt with no price of yesterday. */
const movers = ([first, ...cases]) => [first, ...some(cases, { ...by(cases, v => {
  const exalt = row(v.text, 'Exalted Orb')
  return [`exalt ${!!exalt?.chaos} ${exalt?.graph?.at(-2) == null}`, ...v.cards.flatMap(c => c.sections).flatMap(s => [s.label ?? '', ...(s.rows ?? []).map(r => `${s.label ?? ''} ${r.value === 'No price'}`)])]
}), times: 3 })]
const leagues = (...names) => cases => cases.filter(v => names.includes(v.league))
const mods = cases => each(cases, v => !!v.lines, (l, read) => read ? some(l, { times: 3, least: 30 }) : l)
const searches = cases => each(cases, v => v.kind, (l, kind) => {
  if (kind === 'builds') return l
  if (kind === 'art') return some(l, by(l, v => [`${v.game} ${v.art?.match(/image\/([^/]+)\//) ? 'art' : v.art} ${!!v.name} ${!!v.item}`, `${v.game} ${v.name}`]))
  return some(l, { times: 2, least: 12 })
})

const RULES = {
  'craft/craft-poe1': craft,
  'craft/craft-poe2': craft,
  'craft/anoints-poe1.json': ([v]) => [{ ...v, all: v.all.slice(0, 20) }],
  'craft/anoints-poe2.json': ([v]) => [{ ...v, all: v.all.slice(0, 20) }],
  'price/price-poe1': price,
  'price/price-poe2': price,
  'price/add-poe1': add,
  'price/add-poe2': add,
  'price/picks-poe1': l => some(l, by(l, v => [v.kind])),
  'price/picks-poe2': l => some(l, by(l, v => [v.kind])),
  'price/suggest-poe1': ([first, ...l]) => [first, ...some(l, { times: 4 })],
  'price/suggest-poe2': ([first, ...l]) => [first, ...some(l, { times: 4 })],
  'price/tiers-poe1': l => some(l, by(l, v => [line(v.text, 'Item Class')], 5, 9)),
  'price/tiers-poe2': l => some(l, by(l, v => [line(v.text, 'Item Class')], 5, 9)),
  'price/frame-poe1': unid,
  'price/frame-poe2': unid,
  'market/flips-poe1': l => some(l, by(l, v => [`${v.family} ${v.method}`, `${v.kind} ${v.view}`])),
  'market/decks-poe1': l => some(l),
  'market/dust-poe1': l => some(l),
  'market/map-poe1': l => some(l),
  'market/map-poe2': l => some(l, { times: 2 }),
  'market/market-poe1': l => [...some(l.slice(0, -1)), l.at(-1)],
  'market/market-poe2': l => some(l),
  'market/prices-poe1': l => some(l),
  'market/prices-poe2': l => some(l),
  'market/search-poe2': movers,
  'trades/trades': trades,
  'sessions/log': l => some(l),
  'sessions/mods': mods,
  'sessions/numbers': l => some(l, { times: 2 }),
  'net-worth/rules': cases => each(cases, v => v.k, l => some(l, { times: 2 })),
  'net-worth/runs': runs,
  'net-worth/window': cases => each(cases, v => v.k, l => some(l, { times: 2, least: 12 })),
  'net-worth/sales': sales,
  'net-worth/search': searched,
  'net-worth/store': leagues('L0', 'L2', 'L11', 'L22'),
  'net-worth/store-poe2': leagues('T0', 'T1', 'T3', 'T9'),
  'net-worth/prices-poe1': l => some(l),
  'net-worth/prices-poe2': l => some(l, { times: 2 }),
  'net-worth/worth-poe1': worth,
  'searches/searches': searches,
}

const asked = process.argv.slice(2)
for (const [name, rule] of Object.entries(RULES)) {
  if (asked.length && !asked.includes(name)) continue
  const whole = name.endsWith('.json')
  const file = path.join(here, `${name}${whole ? '' : '.ndjson'}.gz`)
  const text = zlib.gunzipSync(fs.readFileSync(file)).toString()
  const lines = whole ? [text] : text.split('\n').filter(Boolean)
  const all = lines.map(l => JSON.parse(l))
  const kept = rule(all)
  // As they were written, but for those that were cut.
  const at = new Map(all.map((v, i) => [v, lines[i]]))
  const out = kept.map(v => at.get(v) ?? JSON.stringify(v)).join('\n') + (!whole && text.endsWith('\n') ? '\n' : '')
  if (!process.env.LOOK && out !== text) fs.writeFileSync(file, zlib.gzipSync(out, { level: 9 }))
  console.log(`${name}: ${kept.length} of ${all.length}, ${Math.round(out.length / 1024)} of ${Math.round(text.length / 1024)} KB`)
}
