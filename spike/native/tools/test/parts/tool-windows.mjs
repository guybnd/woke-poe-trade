// The tools' own windows: each one opened, used, shut and opened again, on saved
// answers and with what it keeps. More of them are in windows.mjs.
// The same parts are played on the page alone, in testing/e2e/native-windows-parts.spec.ts.
// How to write one: ../WRITING-PARTS.md; parts/loot-filter.mjs has a small whole one.
import fs from 'node:fs'
import http from 'node:http'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part, player, start } from '../player.mjs'
import { Picture, cross, grown } from '../png.mjs'
import { sleep } from '../session.mjs'
import craftWindows, { CRAFT, GEMS } from './craft-windows.mjs'
import { HOST, LIB, PAGED, moveWindow, mustLibrary } from './library-window.mjs'
import marketWindows, { DECKS, DUST, FLIPS, MARKET } from './market-windows.mjs'
import { CORES, ESSENCE, SOLVER, WICKER } from './scan-results.mjs'
import { IN, ITEMS, button, config, page as settingsPage, shutSettings, text as settingsText, write as writeRow } from './settings-page.mjs'
import tradeWindows from './trade-windows.mjs'
import { SEARCHES, TRADES, inBox, mustWindow, openWindow, says, shutWindow, tapIn, spot, windowOf, wordsIn } from './trades-read.mjs'
import { wants } from './windows.mjs'
import { searchRow, searchSays, searchUp } from './ctrl-space.mjs'

const show = v => JSON.stringify(v)
const flat = s => (s ?? '').replace(/\s+/g, ' ').trim()

/**
 * The tools of each game, with the name All tools has them under and something that is only there with its contents drawn. The guide, the run timer and the lab are in campaign.mjs, what is in Map mods in map-mods.mjs, in Market and the small price tools in market-windows.mjs.
 * The name is the window's own title, which All tools goes by once the tool was there. testing/e2e/native-tool-names.spec.ts
 * types each into today's All tools, crates/dock/src/tests.rs into the native one.
 */
export const EVERY = [
  ['woke-market-tracker', 'market', '.w-row'],
  ['woke-session-analytics', 'sessions', '[role="tab"]'],
  ['woke-boss-runs', 'boss runs', 'button'],
  ['woke-map-mods', 'map mods', '[data-map-rate]'],
  ['woke-mechanics', 'league mechanics', '[data-mech]'],
  ['woke-pob-builds', 'pob builds', '[title="Reload builds folder"]'],
  ['woke-trade-searches', 'trade searches', '[data-row]'],
  ['woke-trade', 'trades', '[role="tab"]'],
  ['woke-megalo', 'jewel searcher', 'button'],
  ['woke-craft', 'craft', '[data-craft-scratch]'],
  ['woke-regex-library', 'regex library', '[data-row]'],
  ['woke-runeshape-scan', 'expedition solver', 'button', 2],
  ['woke-scarab-flip', 'flips', '[role="tab"]', 1],
  ['woke-disenchant', 'disenchant', '.w-row', 1],
  ['woke-soul-cores', 'soul cores', '[data-soul-core]', 1],
  ['woke-stacked-decks', 'stacked decks', '[role="tab"]', 1],
  ['woke-wickerman', 'wickerman', '[data-woke-wickerman-row]', 1],
  ['woke-scrying', 'scrying', '[data-qa="scrying"]', 1],
  ['woke-essence-scan', 'essence scan', 'button', 1],
  ['woke-atlas-strategies', 'atlas strategies', 'button', 1],
  ['woke-lab-gems', 'lab gems', '[role="tab"]', 1],
  ['woke-challenges', 'challenges', '[data-challenges-hide-done]', 1],
  ['woke-watchers-eye', "watcher's eye", '[data-qa="we-add-open"]', 1]
].map(([type, name, sign, game]) => ({ type, name, sign, game }))
/** Drawn by the app itself: what looks into a window on the page doesn't find them there. */
const OWN = [TRADES, SEARCHES, MARKET, FLIPS, DECKS, DUST, ESSENCE, CORES, WICKER, SOLVER, CRAFT, GEMS, 'woke-scrying', 'woke-pob-builds', 'woke-challenges', 'woke-regex-library', 'woke-boss-runs', 'woke-map-mods', 'woke-mechanics']
/** Those that the tools' page draws. */
export const TOOLS = EVERY.filter(t => !OWN.includes(t.type))
const nameOf = type => EVERY.find(t => t.type === type).name
const titles = JSON.parse(fs.readFileSync(new URL('../titles.json', import.meta.url), 'utf8'))
/** Every tool of the game in the settings, as a player has them who put all of them on. */
const all = (c, game) => {
  // With the title each gave itself back then: All tools goes by it. Without a place each goes to its own.
  for (const t of EVERY) if ((!t.game || t.game === game) && !c.widgets.some(w => w.wmType === t.type)) wants(c, t.type, { anchor: undefined, wmTitle: titles[`poe${game}`][t.type] })
}

// ---- a window of a tool ----

const top = type => `document.querySelector('#overlay-window > [data-wm-type="${type}"]')`
const text = async (p, type, selector = null) => flat(await p.js(`(${top(type)}${selector ? `?.querySelector(${show(selector)})` : ''})?.innerText ?? ''`))
const count = (p, type, selector, words = null) => p.js(`[...(${top(type)}?.querySelectorAll(${show(selector)}) ?? [])].filter(e => e.getClientRects().length && (${show(words)} === null || e.textContent.includes(${show(words)}))).length`)
/** A click on it, scrolled to first. */
async function tap (p, type, selector, said = null) {
  const there = await p.wait(() => p.js(`(() => { const e = [...(${top(type)}?.querySelectorAll(${show(selector)}) ?? [])].find(e => e.getClientRects().length && (${show(said)} === null || e.textContent.includes(${show(said)}))); e?.scrollIntoView({ block: 'nearest' }); return !!e })()`), 5000)
  if (!there) throw new NotReached(`${said ?? selector} isn't in ${type}: ${(await text(p, type)).slice(0, 300) || 'it shows nothing'}`)
  await sleep(250)
  return p.press(selector, type, said)
}
/** Shut by its own button. */
async function shut (p, finds, type) {
  const named = nameOrType(type)
  if (!await p.shows(type)) throw new NotReached(`${named} isn't open, so it can't be shut`)
  const b = await p.box('[data-widget-drag] button[aria-label="Hide"]', type) ?? await p.box('button[aria-label="Hide"]', type)
  // One without such a button is shut from the page: that isn't what is tested here.
  if (b) await p.click(middle(b)); else await p.js(`(() => { const b = [...${top(type)}.querySelectorAll('button')].find(b => /^(close|hide)/i.test(b.title || b.getAttribute('aria-label') || '')); b?.click(); return !!b })()`)
  await p.act('move 5 5')
  return finds.check(`${named} shuts`, await p.wait(async () => !await p.shows(type), 3000))
}
const nameOrType = type => EVERY.find(t => t.type === type)?.name ?? type
const keptOf = (s, type) => config(s)?.widgets.find(w => w.wmType === type)
/** What a tool saved, once it is as `f` wants it. PoE 2's own list is in `poe2`. */
const kept = async (p, s, type, f) => !!await p.wait(() => { const w = keptOf(s, type); try { return !!w && !!f(w) } catch { return false } }, 7000, 150)

// ---- this PC's page in a site's place ----

const PAGES = {
  // Results of a live search. A new one comes with /add.
  live: () => `<div class="resultset"><div class="row" data-id="0"><span class="itemName">Old ring</span><span data-field="price">1 chaos</span></div></div><script>setInterval(async () => { const n = await (await fetch('/new')).json(); for (const r of n) { const d = document.createElement('div'); d.className = 'row'; d.dataset.id = r.id; d.innerHTML = '<span class="itemName">' + r.name + '</span><span data-field="price">' + r.price + '</span>'; document.querySelector('.resultset').prepend(d) } }, 300)</script>`
}
/** What a page says it did is in `said`. */
export async function pages () {
  const said = [], fresh = []
  const server = http.createServer((q, a) => {
    const at = new URL(q.url, 'http://127.0.0.1')
    if (at.pathname === '/said') { said.push(at.searchParams.get('what')); a.writeHead(204); return a.end() }
    if (at.pathname === '/new') { a.writeHead(200, { 'content-type': 'application/json' }); return a.end(show(fresh.splice(0))) }
    const page = PAGES[at.searchParams.get('as')]
    a.writeHead(page ? 200 : 404, { 'content-type': 'text/html; charset=utf-8' })
    a.end(page ? `<!doctype html><title>Woke test page</title><body><script>const say = what => fetch('/said?what=' + encodeURIComponent(what))</script>${page(at.searchParams.get('text') ?? '')}<script>say('up')</script></body>` : '')
  })
  await new Promise((resolve, reject) => { server.on('error', reject); server.listen(0, '127.0.0.1', resolve) })
  const url = (as, text = '', at = '/') => `http://127.0.0.1:${server.address().port}${at}?as=${as}&text=${encodeURIComponent(text)}`
  return { url, said, fresh, shut: () => { server.closeAllConnections(); server.close() } }
}
/** All tools shut, whatever a start left open. */
export async function allShut (p) {
  await p.overlay(true)
  await sleep(1500)
  // What has no button to shut it, a strip of the dock on the page, stays.
  for (let i = 0, was = null; i < 6; i++) { const now = await p.tidy(); if (now === 'rested' || now === was) return; was = now }
}
const open = o => async ctx => {
  const own = await pages()
  try {
    const s = await player(ctx, { run: 'tools', title: `Woke tools ${ctx.game}`, saved: true, change: c => all(c, ctx.game), ...o(ctx) })
    // A start on the same folder is another session: the page server stays the first one's.
    s.pages = own
    const { after } = s
    s.after = () => { own.shut(); after?.() }
    await allShut(s.player)
    return s
  } catch (e) { own.shut(); throw e }
}

// ---- the parts ----

const listOf = (w, game) => (game === 2 ? w.poe2?.entries : w.entries) ?? []
const SITE = game => `https://www.pathofexile.com/${game === 2 ? 'trade2/search/poe2' : 'trade/search'}/Standard`

const others = part('other-tool-windows', 60, "The search finds a unique and opens it, and comes back after it was shut.", 'What the numbers in them say.', async (p, finds, ctx) => {
  const search = async () => { await p.key('Ctrl+Space'); return p.wait(() => searchUp(p), 6000) }
  if (finds.check('Ctrl + Space opens the search', await search())) {
    await p.act('type headhunter')
    finds.check('it finds Headhunter', await p.wait(() => searchRow(p, 'Headhunter'), 6000), searchSays(p).slice(0, 200))
    await sleep(600)
    finds.check('with its base', await p.wait(() => /(Leather|Heavy) Belt/.test(searchSays(p)), 3000), searchSays(p).slice(0, 300))
    await p.key('Enter')
    const checked = () => p.places('overlay', 'words').some(w => w[0].includes('Headhunter'))
    finds.check('Enter opens its price check in place of the search', await p.wait(() => checked() && !searchUp(p), 6000), show(p.places('overlay', 'words').map(w => w[0]).slice(0, 12)))
    for (let i = 0; i < 4 && !await p.front(); i++) { await p.key('Escape'); await sleep(400) }
    finds.check('Escape goes back to the game', await p.front() && !searchUp(p))
    finds.check('and it opens again', await search())
    for (let i = 0; i < 4 && !await p.front(); i++) { await p.key('Escape'); await sleep(400) }
  }
}, { covers: ['other-tool-windows'] })

const campaign = part('other-tool-windows/campaign', 120, "Campaign opens its page of the settings, and League mechanics its window with the mechanics, for a new player and with an entry in the settings that says nothing but which tool it is.", '', async (p, finds, ctx, s) => {
  const MECHANICS = 'woke-mechanics', listed = p => inBox(p, windowOf(p, MECHANICS)).filter(a => a[0].startsWith('mechanic-')).length
  const both = async (p, how) => {
    for (let n = 1; n <= 2; n++) {
      finds.check(`${how}: Campaign opens its page, time ${n}`, await openWindow(p, IN, 'campaign') && await p.wait(() => p.place('overlay', 'page Campaign & run timer', 'words'), 4000), settingsText(p).slice(0, 200))
      const rows = () => inBox(p, p.place('overlay', 'main')).filter(a => a[0].startsWith('row ')).map(a => a[0])
      finds.check(`${how}: the page has its switches, time ${n}`, await p.wait(() => rows().length > 2, 3000), rows().join(', ') || settingsText(p).slice(0, 200))
      if (p.place('overlay', IN)) await shutSettings(p)
      const up = await openWindow(p, MECHANICS, nameOf(MECHANICS))
      finds.check(`${how}: League mechanics opens, time ${n}`, up && await p.wait(() => listed(p) > 3, 5000), wordsIn(p, windowOf(p, MECHANICS)).slice(0, 20).join(', '))
      if (up) finds.check(`${how}: and shuts, time ${n}`, await shutWindow(p, MECHANICS))
    }
  }
  await both(p, 'a new player')
  const bare = ['woke-campaign', MECHANICS]
  const after = await ctx.again({ before: folder => {
    const file = path.join(folder, 'apt-data/config.json'), c = JSON.parse(fs.readFileSync(file, 'utf8'))
    c.widgets = [...c.widgets.filter(w => !bare.includes(w.wmType)), ...bare.map((wmType, i) => ({ wmId: 900 + i, wmType, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['uninitialized'] }))]
    fs.writeFileSync(file, show(c))
  } })
  await both(after, 'an entry with nothing but its type filled in')
  const now = await after.wait(() => bare.map(t => keptOf(s, t)).every(w => typeof w?.wmId === 'number'), 7000, 200)
  finds.check('the entries were filled in, each with a number of its own', now && new Set(config(s).widgets.map(w => w.wmId)).size === config(s).widgets.length, show(bare.map(t => keptOf(s, t)?.wmId)))
}, { covers: ['other-tool-windows/campaign'] })

const link = part('regex-and-search-tools', 80, 'A trade link added in the settings is in Trade searches, and a click opens it.', "The trade site itself isn't asked for anything: only that the link counts as opened. Adding, sending and removing a search of the Regex library: regex-window.", async (p, finds, ctx, s) => {
  const url = `${SITE(ctx.game)}/WokeTest1`, saved = () => listOf(keptOf(s, SEARCHES) ?? {}, ctx.game).find(e => e.name === 'Woke test link')
  await settingsPage(p, 'Trade searches')
  await button(p, 'Add a search')
  await writeRow(p, 'Link', url)
  await writeRow(p, 'Name', 'Woke test link')
  finds.check('the link is in the settings file', await kept(p, s, SEARCHES, () => saved()?.url === url), show(listOf(keptOf(s, SEARCHES) ?? {}, ctx.game).slice(-1)))
  await shutSettings(p)
  await mustWindow(p, SEARCHES, 'trade searches')
  const id = saved()?.id
  finds.check('it is in Trade searches', await spot(p, SEARCHES, `saved-${id}`, 5000) && says(p, SEARCHES, 'Woke test link'), wordsIn(p, windowOf(p, SEARCHES)).join(', '))
  // A test start asks no page of the trade site: that it opens there is counted, and the site stays by hand.
  await tapIn(p, SEARCHES, `saved-${id}`)
  finds.check('a click on it opens it, once', await kept(p, s, SEARCHES, () => saved()?.openCount === 1), show(saved()))
  finds.check('Trade searches shuts', await shutWindow(p, SEARCHES))
}, { covers: ['regex-and-search-tools'] })

const data = part('tool-data', 300, "Every tool the tools' page draws opens from All tools with its contents, throws no error, and all its own files and pictures are there; shut, each opens again.", "Pictures from the game's site aren't there in a test, so whether those are drawn is only in the pictures of the other parts.", async (p, finds, ctx) => {
  const own = TOOLS.filter(t => !t.game || t.game === ctx.game)
  // A file of our own that isn't there. The answers of other sites are saved ones, and not every one is.
  await p.js(`performance.setResourceTimingBufferSize(20000); 0`)
  const missing = () => p.js(`performance.getEntriesByType('resource').filter(e => { const u = new URL(e.name); return u.origin === location.origin && !u.pathname.startsWith('/proxy') && e.responseStatus >= 400 }).map(e => e.name)`)
  const broken = type => p.js(`[...${top(type)}.querySelectorAll('img')].filter(e => e.complete && !e.naturalWidth && new URL(e.src, location.href).origin === location.origin).map(e => e.getAttribute('src'))`)
  let pictures = 0
  for (const t of own) {
    const from = p.errors.length
    const up = await p.open(t.type, t.name)
    if (!finds.check(`${t.name} opens`, up)) { await p.tidy(); continue }
    finds.check(`${t.name} has its contents`, await p.wait(async () => await count(p, t.type, t.sign) > 0, 8000), (await text(p, t.type)).slice(0, 200) || 'nothing')
    await sleep(400)
    const none = await broken(t.type)
    finds.check(`${t.name}: every picture of ours is drawn`, !none.length, show(none.slice(0, 5)))
    pictures += await p.js(`[...${top(t.type)}.querySelectorAll('img')].filter(e => e.naturalWidth > 0).length`)
    finds.check(`${t.name} throws nothing`, p.errors.length === from, p.errors.slice(from).join('; '))
    // With the overlay still up: once that is hidden nothing shows, shut or not.
    await shut(p, finds, t.type)
    await p.tidy()
  }
  const first = own[0]
  finds.check(`${first.name} opens again after all of them`, await p.open(first.type, first.name) && await p.wait(async () => await count(p, first.type, first.sign) > 0, 8000))
  finds.check('there were pictures to look at', pictures > own.length, String(pictures))
  const no = await missing()
  finds.check('no file of ours was asked for that is not there', !no.length, show(no.slice(0, 6)))
}, { covers: ['tool-data'] })


/** Each: what is done in it, and what has to be there of it after a restart. */
const EIGHT = {
  'woke-watchers-eye': {
    use: async (p, finds, s, t) => {
      await tap(p, t, '[data-qa="we-add-open"]')
      await p.act('type hatred')
      await sleep(400)
      await p.key('Enter')
      finds.check("Watcher's Eye: Hatred and its mods are there", await p.wait(async () => await count(p, t, '[data-qa="we-aura-Hatred"]') === 1 && await count(p, t, '[data-qa="we-mod"]') > 2, 4000), (await text(p, t)).slice(0, 200))
      // Its box: the list of auras stays open over the middle of the row.
      await tap(p, t, '[data-qa="we-mod"] > span:first-child')
      finds.check("Watcher's Eye: a click ticks a mod", await p.wait(async () => await count(p, t, '[data-qa="we-mod"][aria-checked="true"]') === 1, 2000))
    },
    still: async (p, t) => await count(p, t, '[data-qa="we-aura-Hatred"]') === 1 && await count(p, t, '[data-qa="we-mod"][aria-checked="true"]') === 1
  }
}
const eight = part('poe-1-tool-windows', 300, 'Each tool of the page only PoE 1 has is used once: a filter, an order, a tick, a tab. What was picked is there after it was shut and after a restart.', "What their numbers say. The guide of Challenges is a page of this PC, and its own ticks are the guide's to keep.", async (p, finds, ctx, s) => {
  const did = []
  for (const [type, { use, still }] of Object.entries(EIGHT)) {
    const name = nameOf(type)
    if (!finds.check(`${name} opens`, await p.open(type, name))) { await p.tidy(); continue }
    // One that can't be used is a FAIL of that one: the others are still played.
    try { await use(p, finds, s, type) } catch (e) { finds.check(`${name} can be used`, false, e.message); await p.tidy(); continue }
    if (!finds.check(`${name}: what was picked is there`, await p.wait(() => still(p, type, s), 7000))) { await p.tidy(); continue }
    await p.keep(type)
    await shut(p, finds, type)
    finds.check(`${name}: and after it was shut`, await p.open(type, name) && await p.wait(() => still(p, type, s), 4000))
    await p.tidy()
    did.push([type, still])
  }
  if (!finds.check('there is something to look for after a restart', did.length > 0)) return
  const p2 = await ctx.again()
  for (const [type, still] of did) {
    const name = nameOf(type)
    finds.check(`${name}: and after a restart`, await p2.open(type, name) && await p2.wait(() => still(p2, type, s), 9000), (await text(p2, type)).slice(0, 200))
    await p2.tidy()
  }
}, { covers: ['poe-1-tool-windows'] })

// ---- the real sites: only with --live, signed in nowhere ----

/** A site the player's browser may not ask, or that is down, shows the browser's own error page: then nothing was proven. */
async function loaded (target, host) {
  const at = await new Promise((resolve, reject) => {
    const ws = new WebSocket(target.webSocketDebuggerUrl)
    const give = v => { clearTimeout(late); try { ws.close() } catch {} resolve(v) }
    const late = setTimeout(() => give(null), 8000)
    ws.onopen = () => ws.send(JSON.stringify({ id: 1, method: 'Runtime.evaluate', params: { expression: 'location.href', returnByValue: true } }))
    ws.onmessage = e => { const m = JSON.parse(e.data); if (m.id === 1) give(m.result?.result?.value ?? null) }
    ws.onerror = () => { clearTimeout(late); reject(new NotReached(`${host} can't be asked what it shows`)) }
  })
  if (at === null || at.startsWith('chrome-error:')) throw new NotReached(`${host} didn't load in the tool: the browser of this run is kept from other sites (player.mjs), or the site is down`)
}
const real = part('sites-in-tools', 150, "The regex site and, in PoE 1, the challenge guide come up in their tools as pages of their own, with another of our windows over them. With the keyboard in the site Escape, Ctrl + W and Shift + Space each go back to the game.", 'The trade site and the wiki: the trade site is never asked by a script. What the sites themselves show is in the pictures.', async (p, finds, ctx) => {
  const up = async host => (await p.pages()).find(t => { try { return new URL(t.url).host === host } catch { return false } }), CHALLENGES = 'woke-challenges', GUIDE = 'craniumviolence.github.io'
  const host = HOST[ctx.game], beside = () => spot(p, LIB, 'beside', 6000)
  await mustLibrary(p)
  await tapIn(p, LIB, 'generate')
  if (!await beside()) throw new NotReached("the site didn't open beside the list")
  if (!finds.check(`${host} is a page of its own`, await p.wait(() => up(host), 20000, 300), show((await p.pages()).map(t => t.url).slice(0, 8)))) return
  await sleep(2500)
  await loaded(await up(host), host)
  finds.check('and has a title', !!(await up(host)).title, (await up(host)).title)
  await p.act('move 5 5'); await sleep(300)
  const site = await beside(), bare = await p.shot('real-site'), of = f => bare.share(grown(site, -8), f).share
  finds.check('it is drawn, more than one colour', of((r, g, b) => r > 240 && g > 240 && b > 240) < 0.98 && of((r, g, b) => r + g + b < 24) < 0.98)
  await mustWindow(p, TRADES, 'trades')
  const c = cross(await moveWindow(p, TRADES, site[0] + 80, site[1] + 80), site)
  await p.act('move 5 5'); await sleep(300)
  if (c[2] < 60 || c[3] < 60) finds.unproven(`Trades and the site weren't at the same place: ${show(windowOf(p, TRADES))}, ${show(site)}`)
  else { const by = (await p.shot('real-site-under')).changed(bare, c); finds.check('another window lies over it', by.share > 0.3, `${Math.round(by.share * 100)} % of its place changed`) }
  await p.keep('real-site-under')
  await shutWindow(p, TRADES)
  for (const k of ['Escape', 'Ctrl+W', 'Shift+Space']) {
    await p.overlay(true)
    const at = await beside()
    if (!at) { finds.check(`the site is there for ${k}`, false); continue }
    await sleep(400)
    // Its empty edge: a click that picks nothing.
    await p.click([at[0] + at[2] - 30, at[1] + at[3] - 30])
    if (!finds.check(`the overlay has the keyboard before ${k}`, !await p.front())) continue
    await p.key(k)
    finds.check(`${k} on the site goes back to the game`, await p.wait(() => p.front(), 2500))
  }
  await p.overlay(true)
  if (await spot(p, LIB, 'close')) await shutWindow(p, LIB)
  if (ctx.game === 1) {
    await mustWindow(p, CHALLENGES, nameOf(CHALLENGES))
    finds.check('the challenge guide is a page of its own', await p.wait(() => up(GUIDE), 20000, 300), show((await p.pages()).map(t => t.url).slice(0, 8)))
    await sleep(2500)
    await loaded(await up(GUIDE), GUIDE)
    const ticks = () => inBox(p, windowOf(p, CHALLENGES)).filter(a => /^tick-\d+$/.test(a[0])).length
    finds.check('and its challenges are listed', await p.wait(() => ticks() > 5, 15000, 300), `${ticks()} of them in view`)
    await p.keep('real-guide')
    await shutWindow(p, CHALLENGES)
  }
}, { covers: ['sites-in-tools'], live: true, sites: ['poe.re', 'poe2.re', 'craniumviolence.github.io'] })

/** Today's own size of a panel, for a page `high` CSS pixels high (renderer/src/web/woke/ui/scale.ts, `autoScale`). */
export const panelSize = high => Math.min(160, Math.max(70, Math.round(high / 1080 * 100 / 5) * 5)) / 100
/**
 * Where a window's title bar has to be in a game of another size: its corner at the same share of the game, as today's
 * app saves a window's place (renderer/src/web/overlay/Widget.vue, `anchor`), and as big as its panels are there.
 */
export function movedTo ([x, y, w, h], from, to, z) {
  const by = panelSize(to[1] / z) / panelSize(from[1] / z)
  return [x * to[0] / from[0], y * to[1] / from[1], w * by, h * by].map(Math.round)
}
/** Where a picture has the colour of `marked` near `box`: `[x, y, w, h]`, or null. */
export function markIn (pic, box) {
  let [l, t, r, b] = [Infinity, Infinity, -1, -1]
  pic.share(grown(box, 60), (red, green, blue, x, y) => {
    if (red < 200 || green > 60 || blue < 200) return false
    ;[l, t, r, b] = [Math.min(l, x), Math.min(t, y), Math.max(r, x), Math.max(b, y)]
    return true
  })
  return r < 0 ? null : [l, t, r - l + 1, b - t + 1]
}
/** The stand-in moved, sized, minimised and behind another program. The Jewel searcher's title bar is what is measured: it's solid, and drawn by the page. */
const over = part('overlay-on-the-game', 200, "With the game moved, made smaller, given another shape and moved while the overlay is open, the page is as big as the game, a tool lies at the same share of the game and has the size its panels have at that height, both as in today's app, and it's drawn where the page says. At the first size again it's the same to the pixel. Minimised or with another program in front nothing of it is left, and back in the game the overlay opens with the tool as it was.", 'A second screen and a screen of another scale: the script has one screen.', async (p, finds, ctx) => {
  const did = async line => { const told = await p.act(line); if (told !== 'true') throw new NotReached(`${line}: ${told}`) }
  /** A picture of the game's window wherever it is: `at` its corner on the screen. */
  const look = async name => {
    const file = `${ctx.name}-over-${name}`.replace(/[^\w-]/g, '_'), at = await p.act(`shot ${file}`)
    if (at === 'none') throw new NotReached(`no picture ${name} to measure`)
    return { at, pic: Picture.read(path.join(p.shots, `${file}.png`)) }
  }
  /** The Jewel searcher's title bar painted over for one picture: where the page says that paint is, and where the picture has it. */
  const marked = async name => {
    const says = await p.js(`(() => { const bar = ${top(PAGED.type)}.querySelector('[data-widget-drag]'), e = document.createElement('i'); e.id = 'woke-mark'; e.style.cssText = 'position:absolute;inset:0;background:#f0f;z-index:9999'; bar.append(e); const r = e.getBoundingClientRect(), z = devicePixelRatio; return new Promise(done => setTimeout(() => done([r.x, r.y, r.width, r.height].map(v => Math.round(v * z))), 400)) })()`)
    try { return { says, has: markIn((await look(`${name}-marked`)).pic, says) } } finally { await p.js("document.getElementById('woke-mark')?.remove(); 0") }
  }
  const z = ctx.screen.dpi / 96
  const page = async () => await p.js('[innerWidth, innerHeight].map(v => Math.round(v * devicePixelRatio))') ?? []
  // The page counts in whole pixels of its own, `z` of the screen's each: 2048 at 150 % are 1365.3, and it says 1366.
  const fit = (is, want) => is.length === 2 && is.every((v, i) => Math.abs(v - want[i]) < z)
  const near = (a, b, by) => a.every((v, i) => Math.abs(v - b[i]) <= by)
  await p.must(PAGED.type, PAGED.name)
  await p.moveTo(PAGED.type, 260, 90)
  await p.act('move 5 5')
  await sleep(500)
  const bar = await p.box('[data-widget-drag]', PAGED.type)
  const first = await look('first'), { w, h } = first.pic
  const [w2, h2] = [Math.round(w * 0.8), Math.round(h * 0.8)]
  if (bar[0] + bar[2] > w2 - 20 || bar[1] + bar[3] > h2 - 20) throw new NotReached(`the tool at ${show(bar)} doesn't fit a game of ${w2} x ${h2}`)
  /** How much of `box` is other in one picture than in another, looked for there `by` pixels off. */
  const other = (pic, than, box, by = 0) => pic.share(box, (r, g, b, x, y) => { const i = ((y + by) * than.w + x + by) * than.each, d = than.data; return Math.max(Math.abs(d[i] - r), Math.abs(d[i + 1] - g), Math.abs(d[i + 2] - b)) > 24 }).share
  // The same bar, looked for eight pixels off, is another picture: so the measure sees that much.
  const off = other(first.pic, first.pic, bar, 8)
  if (!finds.check('its title bar can be told from the same one eight pixels off', off > 0.1, `${Math.round(off * 100)} % is other`)) return
  /** Gives the picture of it, and where its title bar is there. */
  const lies = async (name, [x, y, nw, nh]) => {
    const fits = await p.wait(async () => fit(await page(), [nw, nh]), 4000)
    finds.check(`${name}: the page is as big as the game`, fits, `${show(await page())}, the game ${nw} x ${nh}`)
    await sleep(500)
    const now = await p.box('[data-widget-drag]', PAGED.type), whole = nw === w && nh === h
    const want = whole ? bar : movedTo(bar, [w, h], [nw, nh], z)
    if (!finds.check(`${name}: the tool shows ${whole ? 'where it was' : "at its share of the game, in today's size for it"}`, now && near(now, want, whole ? 0 : 2), `${show(now)}, not ${show(want)}; it was ${show(bar)} on ${w} x ${h}`)) return
    const { at, pic } = await look(name.replace(/\W+/g, '-'))
    if (at !== `${x} ${y}` || pic.w !== nw || pic.h !== nh) throw new NotReached(`the game is at ${at}, ${pic.w} x ${pic.h}, not at ${x} ${y}, ${nw} x ${nh}`)
    if (whole) finds.check(`${name}: and lies there on the game too, to the pixel`, other(pic, first.pic, bar) < 0.05, `${Math.round(other(pic, first.pic, bar) * 100)} % of its title bar is other`)
    const { says, has } = await marked(name.replace(/\W+/g, '-'))
    finds.check(`${name}: and is drawn where the page says`, has && near(has, says, 2), `the picture has its title bar at ${show(has)}, the page says ${show(says)}`)
    return { pic, now }
  }
  try {
    for (const [name, to] of [
      ['moved', [w - w2, h - h2, w2, h2]],
      ['another shape', [40, 30, w2, Math.round(h * 0.95)]],
      ['the whole screen again', [0, 0, w, h]]
    ]) {
      await p.overlay(false)
      await did(`place ${to.join(' ')}`)
      if (!finds.check(`${name}: the overlay opens`, await p.overlay(true) && await p.wait(() => p.shows(PAGED.type), 4000))) continue
      await lies(name, to)
    }
    // The game goes elsewhere under an open overlay.
    const to = [Math.round((w - w2) / 2), Math.round((h - h2) / 2), w2, h2]
    await did(`place ${to.join(' ')}`)
    await p.overlay(true)
    await lies('moved under the open overlay', to)

    const gone = async name => {
      finds.check(`${name}: no tool is left on the screen`, await p.wait(async () => !(await p.tools())?.length, 4000), show(await p.tools()))
      finds.check(`${name}: the game isn't in front`, !await p.front())
    }
    const back = async name => {
      finds.check(`${name}: the game is in front again`, await p.wait(() => p.front(), 4000))
      finds.check(`${name}: with the overlay shut`, !(await p.tools())?.length, show(await p.tools()))
      if (!finds.check(`${name}: its key opens it again`, await p.overlay(true) && await p.wait(() => p.shows(PAGED.type), 4000))) return
      return await lies(name, to)
    }
    await did('minimise')
    await gone('minimised')
    await did('restore')
    // Windows need not give it the front by itself.
    if (!await p.front()) await did('game')
    const drawn = await back('brought back')

    await did('other')
    await gone('another program in front')
    // Against the picture of it from just before, in a game of the same size.
    if (drawn) {
      const { pic } = await look('other'), share = other(pic, drawn.pic, drawn.now)
      finds.check('another program in front: nor in the picture', share > 0.1, `${Math.round(share * 100)} % of the title bar's place is other`)
    }
    // The overlay's key is the other program's own now: that is the test's own window.
    await p.key('Shift+Space')
    await sleep(700)
    finds.check("another program in front: the overlay's key does nothing there", !(await p.tools())?.length, show(await p.tools()))
    await did('game')
    await back('back from the other program')
  } finally {
    // The parts after this one count on a game over the whole screen.
    for (const line of ['restore', 'game', `place 0 0 ${w} ${h}`]) await p.act(line).catch(() => {})
  }
}, { covers: ['overlay-on-the-game'] })

/** `more`: the areas as testing/e2e/native-windows-parts.spec.ts plays them, with the settings each starts with. */
export const SETTINGS = {
  tools: all,
  bare: (c, game) => { all(c, game); c.widgets = c.widgets.filter(w => !['woke-campaign', 'woke-mechanics'].includes(w.wmType)) }
}
/** Nothing on PAGE-NEEDS.md counts, and what is left ends sooner than for a player. */
const ENDS = 20
const needed = part('page-only-when-needed', 300, "With nothing switched on that needs the tools' page, the app starts without it. It comes for a tool of it from All tools, and not for a map checked by key or for Ctrl + Space, which are the app's own; it ends some time after the last one is shut, and not while something typed is in it.",
  "That it isn't started for a player: some of what it does by itself isn't native yet (PAGE-NEEDS.md). How long it stays there: 5 minutes, here 20 s.", async (p, finds, ctx, s) => {
    const there = async () => { try { return (await p.pages()).some(t => t.type === 'page' && t.url.includes('woke.invalid')) } catch { return false } }
    const line = words => s.log.some(l => l.includes(words)), told = [], first = PAGED.name
    if (!line('app: tools: ')) throw new NotReached('the app says nothing of the page: a build from before PAGE-NEEDS.md')
    finds.check('the app finds nothing that needs the page', line('tools: nothing needs the page with no tool open'), s.log.filter(l => l.includes('needed with no tool open')).at(-1))
    await sleep(8000)
    finds.check("the page isn't started with the app", !await there())
    /** From the press until it's drawn, with no browser running. */
    const cold = async (what, press, type) => {
      if (await there()) throw new NotReached(`the page still runs before ${what}`)
      p.mark()
      const from = Date.now()
      await press()
      const page = await p.wait(there, 15000, 30)
      if (!finds.check(`${what} starts the page`, page)) return false
      await p.look()
      const up = await p.wait(() => p.shows(type), 15000, 30)
      const ms = Date.now() - from
      told.push(`${what}: ${ms} ms${p.since().filter(l => l.includes('tools: drawn')).map(l => `, ${l.slice(l.indexOf('drawn'))}`).join('')}`)
      return finds.check(`and it's there with what was pressed (${what})`, up, `after ${ms} ms`)
    }
    /** The game in front, and the page goes. */
    const ends = async what => {
      p.mark()
      await p.tidy()
      const over = await p.wait(async () => p.said('tools: nothing needs the page any more, it ends') && !await there(), (ENDS + 20) * 1000, 300)
      return finds.check(`the page ends after ${what}`, over, p.since().filter(l => l.includes('tools: ')).slice(-4).join(' / '))
    }
    if (!await cold('a tool from All tools', async () => {
      await p.overlay(true)
      await p.allTools()
      await p.act(`type ${first}`)
      await sleep(350)
      await p.key('Enter')
    }, PAGED.type)) return
    // Again, soon: no new page.
    await p.tidy()
    await sleep(5000)
    finds.check('soon after it is still there', await there())
    finds.check('and opens the next tool at once', await p.open('woke-session-analytics', nameOf('woke-session-analytics')) && !p.said('the page loads'))
    if (!await ends('the last tool was shut')) return

    // One that the app draws itself.
    await p.item(ITEMS[ctx.game].map)
    await p.key('Alt+M')
    finds.check('a map is checked by key', await p.wait(() => !!windowOf(p, 'woke-map-check'), 6000))
    await sleep(3000)
    finds.check('and that starts no page', !await there())
    if (!await p.overlay(false)) throw new NotReached('the game is not in front')
    await p.key('Ctrl+Space')
    finds.check('search opens by its key', await p.wait(() => !!searchUp(p), 6000))
    await sleep(3000)
    finds.check('and that starts no page either', !await there())
    await p.tidy()
    // Something half written stays in the box of a tool that is shut.
    if (!await p.open(PAGED.type, first)) throw new NotReached(`${first} didn't open after it`)
    await p.press('[data-qa="megalo-filter"] input, input[data-qa="megalo-filter"]', PAGED.type)
    await p.act('type a')
    await sleep(400)
    p.mark()
    await p.tidy()
    const held = await p.wait(() => p.said("tools: the page doesn't end yet, this one holds something typed"), (ENDS + 20) * 1000, 300)
    finds.check('something typed keeps the page', held && await there(), p.since().filter(l => l.includes('tools: ')).slice(-4).join(' / '))
    fs.appendFileSync(path.join(ctx.results, 'cold-open.md'), `PoE ${ctx.game}\n\n${told.join('\n\n')}\n\n`)
  }, { covers: [] })
export default [
  ...tradeWindows,
  ...craftWindows,
  ...marketWindows,
  { name: 'page-only-when-needed', page: true, start: 60000, open: start(ctx => ({ run: 'tools', page: false, title: `Woke page ${ctx.game}`, saved: true, env: { WOKE_PAGE_DONE: 'all', WOKE_PAGE_ENDS: String(ENDS) }, change: c => all(c, ctx.game) })), parts: [needed] },
  { name: 'tool-windows', page: true, start: 90000, open: open(() => ({})), parts: [others, link, data] },
  { name: 'tool-windows-bare', page: true, start: 90000, open: open(ctx => ({ change: c => SETTINGS.bare(c, ctx.game) })), parts: [campaign] },
  { name: 'tool-windows-poe1', page: true, games: [1], start: 90000, open: open(() => ({})), parts: [eight] },
  { name: 'tool-windows-over', page: true, start: 90000, open: open(() => ({})), parts: [over] },
  { name: 'tool-windows-sites', page: true, start: 90000, open: open(() => ({})), parts: [real] }
]
