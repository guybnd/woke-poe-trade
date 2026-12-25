// The first start takes over what today's app saved, on a made-up user's folder: an empty native,
// one that was used already, a file another program holds, settings that are too old, and setup.
// How to write one: ../WRITING-PARTS.md.
import crypto from 'node:crypto'
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { sleep } from '../session.mjs'
import { TOP, ask, check, config, hold, mustCheck, names, page, search, show, shut, widget } from './settings-page.mjs'
import { SEARCHES, mustWindow, says, shutWindow, windowOf, wordsIn } from './trades-read.mjs'

const TOOK = 'Took over the settings of the app you had.', ADDED = 'Added from the app you had:'
const roaming = user => path.join(user, 'AppData/Roaming')
export const old = (user, app = 'woke-poe-trade') => path.join(roaming(user), app)
const put = (file, what) => { fs.mkdirSync(path.dirname(file), { recursive: true }); fs.writeFileSync(file, typeof what === 'string' ? what : JSON.stringify(what)) }
const json = file => { try { return JSON.parse(fs.readFileSync(file, 'utf8')) } catch { return null } }
const text = file => { try { return fs.readFileSync(file, 'utf8') } catch { return null } }
const poe = game => `poe${game}`

/** Each file and folder below, by what is in it and when it was changed. */
export function sums (folder) {
  const out = {}
  for (const f of fs.readdirSync(folder, { recursive: true, withFileTypes: true })) {
    const at = path.join(f.parentPath, f.name), name = path.relative(folder, at).replaceAll('\\', '/')
    out[name] = f.isDirectory() ? 'folder' : `${crypto.createHash('sha256').update(fs.readFileSync(at)).digest('hex')} ${fs.statSync(at).mtimeMs}`
  }
  return out
}
/** The names that aren't the same in both. */
const other = (a, b) => [...new Set([...Object.keys(a), ...Object.keys(b)])].filter(k => a[k] !== b[k])
export function untouched (finds, when, was, folder) {
  const now = sums(folder), not = other(was, now)
  return finds.check(`${when}: today's folder is as it was, all ${Object.keys(was).length} files and folders`, Object.keys(was).length > 5 && !not.length, not.slice(0, 8).join(', '))
}

// ---- what today's app had ----

/** The id of one's own, far from those a new player has. */
const window = (id, wmType, more) => ({ wmId: id, wmType, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: [], anchor: { pos: 'tl', x: 20, y: 20 }, ...more })
/** What a player of both games had when native first took it over. */
function shared (ctx) {
  const c = json(path.join(ctx.native, 'crates/settings/data/poe1.json')).default
  c.woke = { ...c.woke, setupDone: true, hints: { done: ['price-check-tour', 'loot-filter-tour'] }, seenNews: ['a'] }
  c.widgets.push(
    window(320, 'woke-trade-searches', { entries: [{ id: 1, name: 'Ring of both', url: 'https://www.pathofexile.com/trade/search/Standard/one', category: 'A', tags: [], notes: '' }], folders: [{ name: 'A' }], poe2: { entries: [{ id: 1, name: 'Bow of both', url: 'https://www.pathofexile.com/trade2/search/poe2/Standard/one', category: 'A', tags: [], notes: '' }] } }),
    window(321, 'woke-campaign', { zoneNotes: [{ id: 1, zone: 'The Coast', text: 'left' }], actNotes: { 1: 'one' }, charName: '' }),
    window(323, 'woke-pob-builds', { buildsDir: '', pinned: ['both.xml'], myNotes: { 'both.xml': 'of both' }, byGame: { poe2: { buildsDir: '', pinned: ['two.xml'], myNotes: { 'two.xml': 'of both' } } } })
  )
  return c
}
/** The same after more play in today's app. */
export function newer (ctx) {
  const c = shared(ctx), w = t => widget(c, t)
  c.fontSize = 18
  c.woke.seenNews.push('b')
  w('woke-trade-searches').entries.push({ id: 2, name: 'Amulet of today', url: 'https://www.pathofexile.com/trade/search/Standard/two', category: 'A', tags: [], notes: '' })
  w('woke-trade-searches').poe2.entries.push({ id: 2, name: 'Staff of today', url: 'https://www.pathofexile.com/trade2/search/poe2/Standard/two', category: 'A', tags: [], notes: '' })
  w('woke-campaign').zoneNotes.push({ id: 2, zone: 'The Ledge', text: 'up, says today' })
  w('woke-campaign').actNotes = { 1: 'one of today', 2: 'two of today' }
  Object.assign(w('woke-pob-builds'), { pinned: ['both.xml', 'today.xml'], myNotes: { 'both.xml': 'of both', 'today.xml': 'a build of today' } })
  w('woke-pob-builds').byGame.poe2 = { buildsDir: '', pinned: ['two.xml', 'today2.xml'], myNotes: { 'two.xml': 'of both', 'today2.xml': 'a build of today' } }
  return c
}
/** The same after some use of native. */
function used (ctx) {
  const c = shared(ctx), w = t => widget(c, t)
  c.fontSize = 20
  // The number today's app gave another one.
  w('woke-trade-searches').entries.push({ id: 2, name: 'Belt of native', url: 'https://www.pathofexile.com/trade/search/Standard/three', category: 'A', tags: [], notes: '' })
  w('woke-trade-searches').poe2.entries.push({ id: 2, name: 'Helmet of native', url: 'https://www.pathofexile.com/trade2/search/poe2/Standard/three', category: 'A', tags: [], notes: '' })
  w('woke-campaign').actNotes = { 1: 'one of native' }
  w('woke-campaign').zoneNotes.push({ id: 2, zone: 'The Prison', text: 'says native' })
  return c
}
const prefs = game => ({ wizardShown: true, autoUpdate: false, stashReader: false, stashReaderChosen: true, game: poe(game), gameChosen: true, lastGame: poe(game) })
/** What each regex site and the challenge guide keep on their own pages, and what may not come along. */
const SITES = { 'poe.re': ['poe-re.json', 'A filter of one'], 'poe2.re': ['poe2-re.json', 'A filter of two'], 'craniumviolence.github.io': ['challenge-guide.json', 'Ticks of the guide'] }
/** One thing a site keeps, as Chromium's log of them has it: a record of its own. */
function kept1 (n, site, key, value) {
  const latin = t => Buffer.concat([Buffer.from([1]), Buffer.from(t, 'latin1')])
  const long = b => { const l = []; let n = b.length; while (n > 127) { l.push(n & 127 | 128); n >>= 7 } return Buffer.concat([Buffer.from([...l, n]), b]) }
  const head = Buffer.alloc(13); head.writeBigUInt64LE(BigInt(n)); head.writeUInt32LE(1, 8); head[12] = 1
  const data = Buffer.concat([head, long(Buffer.concat([Buffer.from(`_https://${site}\0`), latin(key)])), long(latin(value))])
  let crc = 0xffffffff
  for (const b of [1, ...data]) { crc ^= b; for (let i = 0; i < 8; i++) crc = crc & 1 ? crc >>> 1 ^ 0x82f63b78 : crc >>> 1 }
  crc = ~crc >>> 0
  const at = Buffer.alloc(7); at.writeUInt32LE(((crc >>> 15 | crc << 17) + 0xa282ead8) >>> 0); at.writeUInt16LE(data.length, 4); at[6] = 1
  return Buffer.concat([at, data])
}
const LISTS = ['woke-market', 'woke-sessions', 'woke-trades', 'woke-death-recap']
/** More of what a site kept on its own page, in the folder of `today`: `{ key: value }`. */
export function onSite (user, site, values) {
  const log = path.join(old(user), 'Local Storage/leveldb/000003.log')
  Object.entries(values).forEach(([key, value], i) => {
    if (/[^\x00-\xff]/.test(key + value)) throw new NotReached(`${key} of ${site} has letters this test can't write`)
    fs.appendFileSync(log, kept1(2000000 + i, site, key, value))
  })
  if (fs.statSync(log).size >= 32768) throw new NotReached(`${site} keeps more than fits in one block of the made-up folder`)
}
/** A made-up folder of today's app, as it writes them. `c`: its settings. */
export function today (ctx, user, c, app) {
  const at = old(user, app)
  put(path.join(at, 'apt-data/config.json'), c)
  put(path.join(at, 'apt-data/woke-app.json'), prefs(ctx.game))
  for (const d of LISTS) for (const g of [d, `${d}-poe2`]) put(path.join(at, g, 'Made up.json'), [{ of: g }])
  put(path.join(at, 'woke-docs/made-up/one.json'), { of: 'both' })
  // The page's looks, as Chromium keeps them: written by today's own page (goldens/setup/storage.mjs).
  const looks = path.join(ctx.native, 'crates/setup/tests/storage', poe(ctx.game))
  for (const f of fs.readdirSync(looks).filter(f => f !== 'expected.json')) { fs.mkdirSync(path.join(at, 'Local Storage/leveldb'), { recursive: true }); fs.copyFileSync(path.join(looks, f), path.join(at, 'Local Storage/leveldb', f)) }
  const log = path.join(at, 'Local Storage/leveldb/000003.log')
  Object.entries(SITES).forEach(([site, [, name]], i) => fs.appendFileSync(log, Buffer.concat([kept1(1000000 + i * 2, site, 'savedFilters', name), kept1(1000001 + i * 2, site, 'access_token', 'MADE-UP-SECRET')])))
  if (fs.statSync(log).size >= 32768) throw new Error('more than one block: these records would be cut')
  // What must never come along.
  put(path.join(at, 'Network/Cookies'), 'MADE-UP-SECRET')
}
/** Its filter, one of each game, with a name to find again. */
function withFilters (c) {
  c.widgets.push(window(390, 'woke-loot-filter', {
    fieldsGame: 'poe2', presets: { currency: { on: true } }, edits: [], savedPricesAt: 1.5, profiles: [{ id: 1, name: 'Filter of two' }], activeProfile: 1,
    byGame: { poe1: { presets: { currency: { on: true } }, profiles: [{ id: 1, name: 'Filter of one' }], activeProfile: 1 } }
  }))
  return c
}
/** Native as it was before its first start: only what the test keeps there stays. */
function empty (kept) { for (const f of fs.readdirSync(kept)) if (!['shots', 'items'].includes(f)) fs.rmSync(path.join(kept, f), { recursive: true, force: true, maxRetries: 10, retryDelay: 200 }) }
/** All text in a folder's files, to look for a name or a secret. */
const holds = (folder, word) => fs.existsSync(folder) && fs.readdirSync(folder, { recursive: true, withFileTypes: true }).some(f => f.isFile() && fs.readFileSync(path.join(f.parentPath, f.name)).includes(word))

/** What came over is all there. */
function cameOver (finds, ctx, s, when) {
  const from = old(s.user), looks = json(path.join(s.kept, 'apt-data/page-storage.json'))?.values, want = json(path.join(ctx.native, 'crates/setup/tests/storage', poe(ctx.game), 'expected.json'))
  const missing = LISTS.flatMap(d => [d, `${d}-poe2`]).map(d => `${d}/Made up.json`).concat('woke-docs/made-up/one.json').filter(f => text(path.join(s.kept, f)) === null || text(path.join(s.kept, f)) !== text(path.join(from, f)))
  finds.check(`${when}: every list and note of both games is there`, !missing.length, missing.join(', '))
  const c = config(s), e = c && widget(c, 'woke-trade-searches')
  finds.check(`${when}: so are the settings`, c?.fontSize === 18 && e?.entries.some(e => e.name === 'Amulet of today') && e.poe2.entries.some(e => e.name === 'Staff of today'), show([c?.fontSize, e?.entries.map(e => e.name)]))
  const no = Object.keys(want).filter(k => looks?.[k] !== want[k])
  finds.check(`${when}: and all ${Object.keys(want).length} looks`, looks && !no.length, looks ? `not as they were: ${no.join(', ')}` : 'no looks file')
  for (const [g, name] of [[1, 'Filter of one'], [2, 'Filter of two']]) finds.check(`${when}: the filter of PoE ${g} came along`, holds(path.join(s.kept, 'loot', poe(g)), name))
  for (const [site, [file, name]] of Object.entries(SITES)) { const v = json(path.join(s.kept, file)); finds.check(`${when}: what was saved on ${site} is ready for its page, and nothing else of it`, show(v?.values) === show({ savedFilters: name }), show(Object.keys(v?.values ?? {}))) }
  if (ctx.game === 2) finds.check(`${when}: and PoE 2's days of prices`, fs.readdirSync(s.kept).some(f => /^poe2-price-days-.+\.json$/.test(f)), fs.readdirSync(s.kept).join(', '))
}
const noSecret = (finds, s) => finds.check('no login of today\'s app came along', fs.existsSync(path.join(old(s.user), 'Network/Cookies')) && ![s.kept, path.join(s.kept, 'apt-data')].some(d => fs.readdirSync(d, { withFileTypes: true }).some(f => f.isFile() && fs.readFileSync(path.join(d, f.name)).includes('MADE-UP-SECRET'))) && !fs.existsSync(path.join(s.kept, 'Network')))

// ---- the parts ----

const area = (name, before, parts, more = {}) => ({ name, page: true, start: 60000, open: start(ctx => ({ run: 'import', saved: true, page: false, before: (kept, user) => before(ctx, user, kept), ...more })), parts })
/** The app started itself again: up when it says so once more. */
const upAgain = p => p.wait(() => p.said('ready'), 60000)

const taking = part('taking-over-your-settings', 260, 'The first start brings over settings, lists, looks and filters of both games and changes nothing in the old folder. With a file another program holds it says so, and Try again finishes it. With only the folder of Awakened PoE Trade there, that one comes over.', "That a login isn't lost: none comes along, on purpose. The folders are made up. That poe.re and poe2.re show the filters: only that they are ready for their pages, no site is opened.", async (p, finds, ctx, s) => {
  const from = old(s.user), lost = path.join(from, 'woke-trades/Made up.json'), was = before.get(s.kept).from
  finds.check('the log says it took them over', p.said(TOOK), s.log.filter(l => /the app you had/.test(l)).join(' | '))
  finds.check('and nothing is left to say', !json(path.join(s.kept, 'takeover.json'))?.why && json(path.join(s.kept, 'caught-up.json'))?.done === true, show([json(path.join(s.kept, 'takeover.json')), json(path.join(s.kept, 'caught-up.json'))]))
  cameOver(finds, ctx, s, 'at first')
  noSecret(finds, s)
  finds.check('a price check works with them', await check(p, ctx, 'ring') === 'window', names(p))
  await p.keep('took-over')
  await shut(p)
  untouched(finds, 'after it', was, from)

  // One file nobody else may read.
  let held = null, q
  try {
    q = await ctx.again({ before: kept => { empty(kept); held = hold(lost, 120, 'None') } })
    const why = json(path.join(s.kept, 'takeover.json'))
    finds.check('with a file held, the log says that not all came over', q.said('Took over the settings of the app you had, not all of it.'), show(why))
    finds.check('and names the file', why?.partly === true && /woke-trades\/Made up\.json/.test(why.why), show(why))
    finds.check('it is not there', !fs.existsSync(path.join(s.kept, 'woke-trades/Made up.json')))
    await q.overlay(true)
    finds.check('the overlay says so', await q.at('overlay', 'notice-takeover', 5000) && q.place('overlay', "Some of your old settings didn't come over", 'words'), names(q))
    await q.keep('not-all')
  } finally { held?.kill() }
  await sleep(500)
  q.mark()
  await q.tap('overlay', 'takeover-again')
  if (!finds.check('Try again starts the app once more', await upAgain(q))) return
  finds.check('and this time all of it comes over', q.said(TOOK))
  cameOver(finds, ctx, s, 'after Try again')
  await sleep(1500)
  await q.overlay(false)
  await q.overlay(true)
  finds.check('nothing is said any more', await q.at('overlay', 'all-tools', 5000) && !q.place('overlay', 'notice-takeover'), names(q))
  await q.keep('all')
  await q.overlay(false)
  untouched(finds, 'after both tries', was, from)

  const apt = old(s.user, 'awakened-poe-trade')
  let aptWas
  const r = await ctx.again({ before: (kept, user) => { empty(kept); fs.rmSync(from, { recursive: true, force: true }); today(ctx, user, withFilters(newer(ctx)), 'awakened-poe-trade'); aptWas = sums(apt) } })
  finds.check("with only Awakened PoE Trade's folder there, that is taken over", r.said(TOOK) && config(s)?.fontSize === 18, show(config(s)?.fontSize))
  untouched(finds, 'after that', aptWas, apt)
})

/** Native's own list of checks, once the last one is in it. */
const LOG = 'woke-docs/price-log/checks.json'
const logged = async (p, s, more = 0) => await p.wait(() => { const l = json(path.join(s.kept, LOG)); return l?.length > more && l }, 12000, 200) || null
async function firstCheck (p, ctx, s) {
  await mustCheck(p, ctx, 'ring')
  if (!await search(p)) throw new NotReached(`no listings came: ${names(p)}`)
  const l = await logged(p, s)
  if (!l) throw new NotReached('the first check was not written down')
  await shut(p)
  return l.at(-1)
}
const DAY = 86400000
const ownChecks = part('taking-over-your-settings/your-own-checks', 150, "Two older checks of a ring in today's app's list are in native's after the takeover, and a new check of that ring joins them and shows its graph.", 'That today\'s app names the search the same: the made-up list has the name native gives it, which goldens compare. What the graph says is in the picture.', async (p, finds, ctx, s) => {
  const mine = await firstCheck(p, ctx, s), from = old(s.user), now = Date.now()
  const had = [{ ...mine, ts: now - 3 * DAY, fair: mine.fair * 0.5 }, { ...mine, ts: now - DAY, fair: mine.fair * 0.8 }]
  let was
  const q = await ctx.again({ before: (kept, user) => { empty(kept); put(path.join(old(user), LOG), had); was = sums(from) } })
  finds.check('taken over', q.said(TOOK))
  finds.check('both older checks are there', show(json(path.join(s.kept, LOG))) === show(had), show(json(path.join(s.kept, LOG))))
  await mustCheck(q, ctx, 'ring')
  await search(q)
  const all = await logged(q, s, 2)
  finds.check('the new one is the third of the same search', all?.length === 3 && all.every(e => e.key === mine.key) && show(all.slice(0, 2)) === show(had), show(all))
  if (finds.check('the price has a graph', await q.at('overlay', 'ninja-mark', 4000), names(q))) {
    await q.tap('overlay', 'ninja-mark')
    finds.check('which opens', await q.at('overlay', 'price-chart'), names(q))
    await sleep(600)
    await q.keep('my-checks')
  }
  await shut(q)
  untouched(finds, 'after it', was, from)
  finds.unproven('the three checks are in the list and the graph opens; that it says "My checks" with their prices and dates is for a person to see in the picture my-checks')
})

/** So many files that a start can be cut in the middle of them. */
const MANY = 400
const later = part('taking-over-your-settings/added-later', 240, "Native was used first. What today's app has besides is added at the next start, once, and nothing of native's own is lost. A start that is ended half way is finished by the next.", '', async (p, finds, ctx, s) => {
  const mine = await firstCheck(p, ctx, s), from = old(s.user)
  const theirs = { ...mine, key: 'madeup1', label: 'Made up', ts: Date.now() - 2 * DAY, fair: 7 }
  let was, own
  const q = await ctx.again({ before: (kept, user) => {
    own = config(s)
    if (!own) throw new NotReached('native has no settings after its first end')
    today(ctx, user, newer(ctx)); put(path.join(old(user), LOG), [theirs]); was = sums(from)
  } })
  finds.check('the log says what was added', q.said(ADDED), q.session.log.filter(l => /the app you had/.test(l)).join(' | '))
  const list = json(path.join(s.kept, LOG))
  finds.check('the check made here is as it was, and theirs is beside it', list?.length === 2 && list.some(e => show(e) === show(mine)) && list.some(e => e.key === 'madeup1'), show(list))
  finds.check('their files are there', text(path.join(s.kept, 'woke-trades/Made up.json')) === text(path.join(from, 'woke-trades/Made up.json')))
  untouched(finds, 'after it', was, from)
  const r = await ctx.again()
  finds.check('the start after adds nothing', !r.said(ADDED) && show(json(path.join(s.kept, LOG))) === show(list))

  // From before it was added again, with much more to add; ended while the files are being copied.
  let cut = null, half = false, lost = false
  const copy = path.join(s.kept, 'catch-up-copy'), done = path.join(s.kept, 'caught-up.json')
  const fresh = (kept, user) => {
    for (const f of ['caught-up.json', 'woke-trades', 'woke-trades-poe2']) fs.rmSync(path.join(kept, f), { recursive: true, force: true })
    put(path.join(kept, 'apt-data/config.json'), own); put(path.join(kept, LOG), [mine])
    for (let i = 0; i < MANY; i++) put(path.join(old(user), `woke-trades/League ${i}.json`), [{ of: i, long: 'x'.repeat(20000) }])
    was = sums(from)
  }
  // The copying takes a moment only: a start that got through it before it was seen is made again.
  for (let go = 0; go < 4 && (!half || json(done)?.done === true); go++) {
    cut = null; half = false
    const look = setInterval(() => { if (cut && !half && fs.existsSync(copy)) { half = true; cut.child.kill('SIGKILL') } }, 2)
    try { await ctx.again({ before: fresh, started: x => { cut = x }, crash: go > 0 && lost }) } catch (e) { if (!half) throw e } finally { clearInterval(look) }
    lost = half
  }
  if (!half || json(done)?.done === true) throw new NotReached('the start was over before it could be ended half way')
  // Nobody is left there to be told to quit.
  const last = await ctx.again({ crash: true })
  finds.check('after a start ended half way the next adds it', last.said(ADDED), last.session.log.filter(l => /the app you had/.test(l)).join(' | '))
  const gone = Array.from({ length: MANY }, (_, i) => `woke-trades/League ${i}.json`).filter(f => text(path.join(s.kept, f)) !== text(path.join(from, f)))
  finds.check(`all ${MANY} files are whole`, !gone.length, `${gone.length} not, such as ${gone.slice(0, 3).join(', ')}`)
  const again = json(path.join(s.kept, LOG))
  finds.check('and each check is there once', again?.length === 2 && again.some(e => show(e) === show(mine)), show(again))
  finds.check('no half copy is left', !fs.existsSync(copy) && json(done)?.done === true)
  untouched(finds, 'after all of it', was, from)
})

// ---- a native that was used, with a login, and newer data in today's app ----

/** Made up, and not a login Windows can read: only that nobody writes it. */
const LOGIN = ['login.bin', 'signin.json', 'web/EBWebView/Local State', 'web/EBWebView/Default/Network/Cookies']
const SET = { autoUpdate: false, stashSignedIn: true }
const login = kept => Object.fromEntries(LOGIN.map(f => { try { return [f, fs.readFileSync(path.join(kept, f)).toString('hex')] } catch { return [f, null] } }))
const NAMES = { 1: { build: 'today', search: 'Amulet of today', own: 'Belt of native' }, 2: { build: 'today2', search: 'Staff of today', own: 'Helmet of native' } }
function bothSides (ctx, user, kept) {
  const builds = path.join(user, 'Documents', ctx.game === 2 ? 'Path of Building (PoE2)' : 'Path of Building', 'Builds'), xml = path.join(ctx.repo, 'testing/fixtures', ctx.game === 2 ? 'pob-poe2/Hollow Form Monk.xml' : 'pob/Showcase.xml')
  fs.mkdirSync(builds, { recursive: true })
  for (const n of ctx.game === 2 ? ['two', 'today2'] : ['both', 'today']) fs.copyFileSync(xml, path.join(builds, `${n}.xml`))
  const at = c => { const w = widget(c, 'woke-pob-builds'); (ctx.game === 2 ? w.byGame.poe2 : w).buildsDir = builds; return c }
  today(ctx, user, at(newer(ctx)))
  put(path.join(kept, 'apt-data/config.json'), JSON.stringify(at(used(ctx)), null, 2))
  put(path.join(kept, 'apt-data/woke-app.json'), { ...prefs(ctx.game), ...SET })
  LOGIN.forEach((f, i) => { const a = path.join(kept, f); fs.mkdirSync(path.dirname(a), { recursive: true }); fs.writeFileSync(a, Buffer.from(Array.from({ length: 300 }, (_, k) => (k * 7 + i * 31) % 256))) })
  before.set(kept, { config: text(path.join(kept, 'apt-data/config.json')), login: login(kept), from: sums(old(user)) })
}
/** What was there before the app first started, by its folder. */
const before = new Map()
const named = (c, what) => {
  const s = widget(c, 'woke-trade-searches'), n = widget(c, 'woke-campaign'), all = widget(c, 'woke-pob-builds')
  // On top is the game it was last started for.
  const b = all?.fieldsGame === 'poe2' ? all.byGame?.poe1 : all, two = (all?.fieldsGame === 'poe2' ? all : all?.byGame?.poe2) ?? {}
  return { searches1: s?.entries.map(e => e.name), searches2: s?.poe2?.entries.map(e => e.name), zones: n?.zoneNotes.map(e => e.zone), acts: n?.actNotes, builds1: b?.pinned, notes1: b?.myNotes, builds2: two.pinned, notes2: two.myNotes }[what]
}
const asides = kept => fs.readdirSync(kept).filter(f => f.startsWith('before-import-'))
const both = part('taking-over-your-settings/settings-on-both-sides', 200, "Native was used, has a login and settings of its own; today's app has newer notes, searches and builds. All of those come in, in both games. Native's changes stay, the login's files are the same byte for byte, the settings from before are kept in a folder and the note says so. A second start changes nothing, and today's folder is as it was.", "The login's files are made up: that a real one still counts is seen at the real start. The folder that Old settings opens isn't opened.", async (p, finds, ctx, s) => {
  const was = before.get(s.kept), c = config(s), from = old(s.user)
  const all = (what, want) => finds.check(`${what}: ${want.join(', ')}`, show([...named(c, what) ?? []].sort()) === show([...want].sort()), show(named(c, what)))
  if (!finds.check('the settings are there, whole', c)) return
  all('searches1', ['Ring of both', 'Belt of native', 'Amulet of today'])
  all('searches2', ['Bow of both', 'Helmet of native', 'Staff of today'])
  all('zones', ['The Coast', 'The Prison', 'The Ledge'])
  all('builds1', ['both.xml', 'today.xml'])
  all('builds2', ['two.xml', 'today2.xml'])
  finds.check('the notes of the newer builds too', named(c, 'notes1')?.['today.xml'] === 'a build of today' && named(c, 'notes2')?.['today2.xml'] === 'a build of today')
  const ids = widget(c, 'woke-trade-searches').entries.map(e => e.id)
  finds.check('no two searches have one number', new Set(ids).size === ids.length, show(ids))
  finds.check("native's own changes stay: the text size, its note of an act, its switches", c.fontSize === 20 && named(c, 'acts')?.[1] === 'one of native' && named(c, 'acts')?.[2] === 'two of today' && Object.entries(SET).every(([k, v]) => json(path.join(s.kept, 'apt-data/woke-app.json'))?.[k] === v), show([c.fontSize, named(c, 'acts'), json(path.join(s.kept, 'apt-data/woke-app.json'))]))
  const sameLogin = when => { const now = login(s.kept), not = LOGIN.filter(f => was.login[f] === null || now[f] !== was.login[f]); finds.check(`${when}: the login's ${LOGIN.length} files are the same byte for byte`, !not.length, not.join(', ')) }
  sameLogin('after it')
  const aside = asides(s.kept)
  finds.check('the settings from before are in one folder, to the letter', aside.length === 1 && text(path.join(s.kept, aside[0], 'apt-data/config.json')) === was.config, show(aside))
  finds.check('the log has the note: what was added, what stayed, and where the old ones are', s.log.some(l => /Added \d+ saved things.* from the app you had\. .*stayed\./.test(l) && l.includes('Your settings from before this are in') && l.includes(aside[0] ?? 'no folder')), s.log.filter(l => /the app you had/.test(l)).join(' | '))
  untouched(finds, 'after it', was.from, from)

  await p.overlay(true)
  finds.check('the overlay shows the note', await p.at('overlay', 'notice-joined', 5000) && p.places('overlay', 'words').some(w => /^Added \d+ saved things.* stayed\.$/.test(w[0])), names(p))
  finds.check('with a button to the old settings', p.place('overlay', 'joined-folder'), names(p))
  await p.keep('note')
  await p.tap('overlay', 'joined-dismiss')
  finds.check('Dismiss takes it away', await p.gone('overlay', 'notice-joined'))
  await p.overlay(false)
  await sleep(1500)

  const lists = c => show(['searches1', 'searches2', 'zones', 'acts', 'builds1', 'builds2', 'notes1', 'notes2'].map(w => named(c, w)))
  const q = await ctx.again()
  await sleep(1500)
  finds.check('the second start adds nothing', !q.said('from the app you had') && !q.said(ADDED) && lists(config(s)) === lists(c) && config(s)?.fontSize === 20, lists(config(s)))
  finds.check('and puts nothing else aside', show(asides(s.kept)) === show(aside), show(asides(s.kept)))
  await q.overlay(true)
  finds.check('the note does not come again', await q.at('overlay', 'all-tools', 5000) && !q.place('overlay', 'notice-joined'), names(q))
  await q.overlay(false)
  sameLogin('after the second start')
  untouched(finds, 'after the second start', was.from, from)
})
const shown = part('taking-over-your-settings/both-sides-shown', 120, "After such a start the tools show it: Trade searches has native's own and today's newer one, Settings the note of a zone, and PoB builds the build that was pinned in today's app.", 'It opens no search.', async (p, finds, ctx) => {
  const is = NAMES[ctx.game], inTool = (type, word) => p.wait(() => p.js(`(document.querySelector('#overlay-window > [data-wm-type="${type}"]')?.innerText ?? '').includes(${show(word)})`), 8000, 200)
  await mustWindow(p, SEARCHES, 'trade searches')
  finds.check(`Trade searches has ${is.search}`, await p.wait(() => says(p, SEARCHES, is.search), 8000), wordsIn(p, windowOf(p, SEARCHES)).join(', '))
  finds.check(`and ${is.own}`, await p.wait(() => says(p, SEARCHES, is.own), 3000), wordsIn(p, windowOf(p, SEARCHES)).join(', '))
  await p.keep('searches')
  await shutWindow(p, SEARCHES)
  await p.tidy()
  await p.must('woke-pob-builds', 'pob builds')
  finds.check(`PoB builds has ${is.build}`, await inTool('woke-pob-builds', is.build))
  await p.keep('builds')
  await p.tidy()
  await page(p, 'Campaign')
  finds.check('Settings has the note of The Ledge', await p.wait(() => p.js(`[...(${TOP}?.querySelectorAll('input, textarea') ?? [])].some(e => e.value === 'The Ledge')`), 5000, 200))
  await p.keep('zone-notes')
}, { covers: [] })

// ---- a loot filter in both ----

const WORD = { 1: 'one', 2: 'two' }
const lootOf = (kept, g) => path.join(kept, 'loot', poe(g), 'settings.json')
const games = user => path.join(user, 'Documents/My Games')
/** Each loot filter in the game's own folders. */
const inGame = user => fs.existsSync(games(user)) ? Object.fromEntries(Object.entries(sums(games(user))).filter(([f]) => f.endsWith('.filter'))) : {}
function twoFilters (ctx, user, kept) {
  today(ctx, user, withFilters(newer(ctx)))
  put(path.join(kept, 'apt-data/config.json'), used(ctx))
  put(path.join(kept, 'apt-data/woke-app.json'), prefs(ctx.game))
  // As an earlier build wrote them: a new player's, and one with two prices changed by hand.
  const wrote = json(path.join(ctx.native, 'crates/setup/tests/filter/before-034349a3d.json'))
  for (const g of [1, 2]) {
    put(lootOf(kept, g), wrote[poe(g)][g === ctx.game ? 'fresh' : 'hand'])
    put(path.join(games(user), g === 2 ? 'Path of Exile 2' : 'Path of Exile', 'Made up.filter'), '# made up\n')
  }
  before.set(kept, { from: sums(old(user)), loot: { 1: text(lootOf(kept, 1)), 2: text(lootOf(kept, 2)) }, game: inGame(user) })
}
const lootFilter = part('taking-over-your-settings/your-loot-filter', 120, "Native has a loot filter of each game, one never changed and the other changed by hand, and today's app has another of both. The unchanged one becomes today's; the changed one stays. What was there is kept, the log says both, the game's own folder gets nothing, and a second start changes nothing.", "The filter's window isn't opened, and nothing is saved.", async (p, finds, ctx, s) => {
  const was = before.get(s.kept), mine = ctx.game, not = 3 - mine, from = old(s.user)
  const names = g => json(lootOf(s.kept, g))?.profiles?.map(e => e.name) ?? []
  const right = when => {
    finds.check(`${when}: PoE ${mine}'s filter is today's`, show(names(mine)) === show([`Filter of ${WORD[mine]}`]), show(names(mine)))
    const v = json(lootOf(s.kept, not))?.presets
    finds.check(`${when}: PoE ${not}'s, changed by hand, is still the one from here`, show(names(not)) === show(['My filter']) && v?.currency?.line === 1.5 && v?.chancing?.div === 3, show([names(not), v?.currency?.line, v?.chancing?.div]))
    finds.check(`${when}: the game's own filter folders are as they were`, Object.keys(was.game).length === 2 && !other(was.game, inGame(s.user)).length, other(was.game, inGame(s.user)).join(', '))
  }
  right('after it')
  const kept = asides(s.kept).filter(f => text(path.join(s.kept, f, 'loot', poe(mine), 'settings.json')) === was.loot[mine])
  finds.check('the one from before is kept, to the letter', kept.length === 1, show(asides(s.kept)))
  const said = l => /loot filter/.test(l)
  finds.check('the log says which came over and which stayed', s.log.some(l => l.includes(`Your PoE ${mine} loot filter is now the one from the app you had. Save it once to use it.`)) && s.log.some(l => l.includes(`Your PoE ${not} loot filter stayed as you have it here.`)), s.log.filter(said).join(' | '))
  untouched(finds, 'after it', was.from, from)
  const then = [1, 2].map(g => text(lootOf(s.kept, g)))
  await ctx.again()
  await sleep(1500)
  right('after a second start')
  finds.check('and it wrote neither again', show([1, 2].map(g => text(lootOf(s.kept, g)))) === show(then))
  untouched(finds, 'after a second start', was.from, from)
})

const tooOld = part('old-settings-files', 90, "With settings of an older version in today's folder it says to start today's app first, takes nothing and changes nothing there.", '', async (p, finds, ctx, s) => {
  const from = old(s.user), was = before.get(s.kept).from, why = json(path.join(s.kept, 'takeover.json'))
  finds.check("the log says why, and to start today's app", p.said("Couldn't take over the settings of the app you had: Those settings are from an older version. Update today's app, start it once and try again."), s.log.filter(l => /the app you had/.test(l)).join(' | '))
  finds.check('it is written down, to be offered again', /older version/.test(why?.why ?? '') && why.partly === false, show(why))
  finds.check('nothing came over', !fs.existsSync(path.join(s.kept, 'woke-trades')) && !fs.existsSync(path.join(s.kept, 'woke-docs/made-up')) && config(s)?.fontSize !== 18, fs.readdirSync(s.kept).join(', '))
  await p.keep('too-old')
  untouched(finds, 'after it', was, from)
})

// ---- setup ----

const isSetup = url => url.includes('woke.invalid') && url.includes('#setup')
const setup = part('first-setup', 150, 'With nothing to take over setup opens by itself. Each page follows the one before, Back goes back, Finish saves the game that was picked, and the overlay works after it.', 'The league list and the log of the game: there is no internet, and no game installed.', async (p, finds, ctx, s) => {
  const w = await ask(p, isSetup)
  if (!finds.check('setup opens by itself', w)) return
  const press = word => w.js(`(() => { const b = [...document.querySelectorAll('footer button, footer [role="button"]')].find(b => b.textContent.trim() === ${show(word)}); if (!b || b.disabled) return false; b.click(); return true })()`)
  const step = () => w.js('document.querySelector(\'nav[aria-label="Setup steps"] [aria-current="step"]\')?.textContent.trim() ?? null')
  if (!await p.wait(step, 15000, 200)) throw new NotReached('setup shows no steps')
  await sleep(1000)
  await p.keep('setup')
  const name = ctx.game === 2 ? 'Path of Exile 2' : 'Path of Exile 1'
  const picks = await w.js('[...document.querySelectorAll(\'[data-qa="setup-game"] [role="radio"]\')].map(b => b.textContent.trim())')
  const mine = picks?.find(t => (ctx.game === 2 ? /2$/ : /Exile( 1)?$/).test(t))
  if (finds.check('it asks which game', mine, show(picks))) {
    await w.js(`[...document.querySelectorAll('[data-qa="setup-game"] [role="radio"]')].find(b => b.textContent.trim() === ${show(mine)}).click()`)
    finds.check(`${name} can be picked`, await p.wait(() => w.js(`[...document.querySelectorAll('[data-qa="setup-game"] [role="radio"]')].find(b => b.textContent.trim() === ${show(mine)})?.getAttribute('aria-checked') === 'true'`), 2000, 100))
  }
  const seen = [await step()]
  for (let i = 0; i < 6; i++) {
    if (!await press('Next')) break
    const was = seen.at(-1), now = await p.wait(async () => { const n = await step(); return n !== was && n }, 3000, 100)
    if (!now) break
    seen.push(now)
    if (i === 0) {
      finds.check('Back goes back', await press('Back') && await p.wait(async () => /Game/i.test(await step() ?? ''), 2000, 100), await step())
      await press('Next')
      await p.wait(async () => await step() === now, 2000, 100)
    }
  }
  finds.check('Next goes through all five pages', seen.length === 5 && new Set(seen).size === 5, show(seen))
  await p.keep('setup-end')
  p.mark()
  if (!finds.check('Finish is there', await press('Finish'))) return
  w.close()
  const small = () => json(path.join(s.kept, 'apt-data/woke-app.json'))
  finds.check('it is written down that setup was done, and for which game', await p.wait(() => small()?.wizardShown === true && small()?.lastGame === poe(ctx.game) && config(s)?.woke?.setupDone === true, 6000, 150), show(small()))
  finds.check('its window goes', await p.wait(async () => { try { return !(await p.pages()).some(t => isSetup(t.url)) } catch { return true } }, 6000, 300))
  // For the other game than the one it began with it starts itself again.
  if (await p.wait(() => p.said('ready'), 9000)) await sleep(1500)
  await p.click([p.ctx.screen.w / 2, p.ctx.screen.h * 0.9])
  finds.check('the game is in front again', await p.wait(() => p.front(), 3000))
  await p.overlay(true)
  finds.check('and the overlay opens over it', await p.at('overlay', 'all-tools', 6000), names(p))
  await p.keep('after')
  await p.overlay(false)
})

export default [
  area('import-first', (ctx, user, kept) => { today(ctx, user, withFilters(newer(ctx))); before.set(kept, { from: sums(old(user)) }) }, [taking]),
  area('import-checks', (ctx, user) => today(ctx, user, newer(ctx)), [ownChecks]),
  area('import-later', (ctx, user, kept) => { put(path.join(kept, 'apt-data/config.json'), used(ctx)); put(path.join(kept, 'apt-data/woke-app.json'), prefs(ctx.game)) }, [later]),
  area('import-both', bothSides, [both]),
  area('import-filter', twoFilters, [lootFilter]),
  area('import-both-shown', bothSides, [shown], { page: true }),
  area('import-old', (ctx, user, kept) => { const c = newer(ctx); c.configVersion = 17; today(ctx, user, c); before.set(kept, { from: sums(old(user)) }) }, [tooOld]),
  area('import-setup', () => {}, [setup])
]
