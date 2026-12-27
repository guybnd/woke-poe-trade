// The tools' own windows: each one opened, used, shut and opened again, on saved
// answers and with what it keeps. More of them are in windows.mjs.
// How to write one: ../WRITING-PARTS.md; parts/loot-filter.mjs has a small whole one.
import fs from 'node:fs'
import http from 'node:http'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part, player, start } from '../player.mjs'
import { Picture, cross, grown } from '../png.mjs'
import { sleep } from '../session.mjs'
import { away, shown } from './away.mjs'
import craftWindows, { CRAFT, GEMS } from './craft-windows.mjs'
import jewelWindows, { EYE, JEWELS } from './jewel-windows.mjs'
import { HOST, LIB, moveWindow, mustLibrary, siteIn, withSite } from './library-window.mjs'
import marketWindows, { DECKS, DUST, FLIPS, MARKET } from './market-windows.mjs'
import { CORES, ESSENCE, SOLVER, WICKER } from './scan-results.mjs'
import { IN, ITEMS, button, config, of, page as settingsPage, shutSettings, text as settingsText, write as writeRow } from './settings-page.mjs'
import tradeWindows, { ENDS } from './trade-windows.mjs'
import { O, SEARCHES, TRADES, inBox, names, mustWindow, openWindow, says, shutWindow, tapIn, spot, windowOf, wordsIn } from './trades-read.mjs'
import { wants } from './windows.mjs'
import { searchRow, searchSays, searchUp } from './ctrl-space.mjs'

const show = v => JSON.stringify(v)
const flat = s => (s ?? '').replace(/\s+/g, ' ').trim()

/**
 * The tools of each game, with the name All tools has them under. The guide, the run timer and the lab are in campaign.mjs, what is in Map mods in map-mods.mjs, in Market and the small price tools in market-windows.mjs.
 * The name is the window's own title, which All tools goes by once the tool was there. testing/e2e/native-tool-names.spec.ts
 * types each into today's All tools, crates/dock/src/tests.rs into the native one.
 */
export const EVERY = [
  ['woke-market-tracker', 'market'],
  ['woke-session-analytics', 'sessions'],
  ['woke-boss-runs', 'boss runs'],
  ['woke-map-mods', 'map mods'],
  ['woke-mechanics', 'league mechanics'],
  ['woke-pob-builds', 'pob builds'],
  ['woke-trade-searches', 'trade searches'],
  ['woke-trade', 'trades'],
  ['woke-megalo', 'jewel searcher'],
  ['woke-craft', 'craft'],
  ['woke-regex-library', 'regex library'],
  ['woke-runeshape-scan', 'expedition solver', 2],
  ['woke-scarab-flip', 'flips', 1],
  ['woke-disenchant', 'disenchant', 1],
  ['woke-soul-cores', 'soul cores', 1],
  ['woke-stacked-decks', 'stacked decks', 1],
  ['woke-wickerman', 'wickerman', 1],
  ['woke-scrying', 'scrying', 1],
  ['woke-essence-scan', 'essence scan', 1],
  ['woke-atlas-strategies', 'atlas strategies', 1],
  ['woke-lab-gems', 'lab gems', 1],
  ['woke-challenges', 'challenges', 1],
  ['woke-watchers-eye', "watcher's eye", 1]
].map(([type, name, game]) => ({ type, name, game }))
const nameOf = type => EVERY.find(t => t.type === type).name
const titles = JSON.parse(fs.readFileSync(new URL('../titles.json', import.meta.url), 'utf8'))
/** Every tool of the game in the settings, as a player has them who put all of them on. */
const all = (c, game) => {
  // With the title each gave itself back then: All tools goes by it. Without a place each goes to its own.
  for (const t of EVERY) if ((!t.game || t.game === game) && !c.widgets.some(w => w.wmType === t.type)) wants(c, t.type, { anchor: undefined, wmTitle: titles[`poe${game}`][t.type] })
}

// ---- a window of a tool ----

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
  await writeRow(p, of('Link'), url)
  await writeRow(p, of('Name'), 'Woke test link')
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
/**
 * How far off its place `box` a window is drawn, by its left, right and lower edge: where a line from `reach` pixels
 * outside first meets another colour, 0 on the edge itself and less than that inside. null: nothing is drawn there. Not
 * by the upper edge, whose crest reaches over it.
 */
export function edgesOff (pic, [x, y, w, h], reach = 24) {
  const at = ([a, b]) => { const i = (b * pic.w + a) * pic.each; return [0, 1, 2].map(n => pic.data[i + n]) }
  const first = line => { const ground = at(line(reach)); for (let out = reach; out >= -reach; out--) if (at(line(out)).some((v, i) => Math.abs(v - ground[i]) > 24)) return out; return null }
  const most = lines => { const all = lines.map(first).filter(v => v !== null).toSorted((a, b) => a - b); return all.length > lines.length / 2 ? all[all.length >> 1] : null }
  const [down, across] = [h, w].map(n => [0.3, 0.4, 0.5, 0.6, 0.7].map(s => Math.round(n * s)))
  return { left: most(down.map(d => out => [x - out, y + d])), right: most(down.map(d => out => [x + w - 1 + out, y + d])), below: most(across.map(d => out => [x + d, y + h - 1 + out])) }
}
/** The stand-in moved, sized, minimised and behind another program. The Regex library is what is measured. */
const over = part('overlay-on-the-game', 200, "With the game moved, made smaller, given another shape and moved while the overlay is open, a window lies at the same share of the game and has the size its panels have at that height, both as in today's app, and it's drawn where the app says; so is a site in it. At the first size again it's the same to the pixel. Minimised or with another program in front none of its windows is on the screen by Windows' own word, a click where they were isn't theirs, and the overlay's key is free: the other program gets it. Back in the game the overlay opens with the window as it was.", 'A second screen and a screen of another scale: the script has one screen. The site is a made-up page at its own address.', async (p, finds, ctx) => {
  const did = async line => { const told = await p.act(line); if (told !== 'true') throw new NotReached(`${line}: ${told}`) }
  /** A picture of the game's window wherever it is: `at` its corner on the screen. */
  const look = async name => {
    const file = `${p.ctx.name}-over-${name}`.replace(/[^\w-]/g, '_'), at = await p.act(`shot ${file}`)
    if (at === 'none') throw new NotReached(`no picture ${name} to measure`)
    return { at, pic: Picture.read(path.join(p.shots, `${file}.png`)) }
  }
  const z = ctx.screen.dpi / 96, near = (a, b, by) => a.every((v, i) => Math.abs(v - b[i]) <= by)
  const whole = () => windowOf(p, LIB), title = () => whole() && p.inside(O, whole(), 'title')
  await mustLibrary(p)
  await moveWindow(p, LIB, 260, 90)
  await p.act('move 5 5')
  await sleep(500)
  const bar = await spot(p, LIB, 'title'), box = whole()
  if (!bar) throw new NotReached('the Regex library has no title bar')
  const first = await look('first'), { w, h } = first.pic
  // Clear of the taskbar: that lies over any game that doesn't fill the screen.
  const [w2, h2] = [Math.round(w * 0.8), Math.round(h * 0.8)], bottom = Math.round(60 * z)
  if (box[0] + box[2] > w2 - 40 || box[1] + box[3] > h2 - 40) throw new NotReached(`the window at ${show(box)} doesn't fit a game of ${w2} x ${h2}`)
  /** How much of `box` is other in one picture than in another, looked for there `by` pixels off. */
  const other = (pic, than, box, by = 0) => pic.share(box, (r, g, b, x, y) => { const i = ((y + by) * than.w + x + by) * than.each, d = than.data; return Math.max(Math.abs(d[i] - r), Math.abs(d[i + 1] - g), Math.abs(d[i + 2] - b)) > 24 }).share
  // The same bar, looked for eight pixels off, is another picture: so the measure sees that much.
  const off = other(first.pic, first.pic, bar, 8)
  if (!finds.check('its title bar can be told from the same one eight pixels off', off > 0.1, `${Math.round(off * 100)} % is other`)) return
  const drawn = (name, pic, at) => { const e = edgesOff(pic, at); finds.check(`${name}: and is drawn where the app says`, Object.values(e).every(v => v !== null && Math.abs(v) <= 3), `its edges are off by ${show(e)} at ${show(at)}`) }
  drawn('at first', first.pic, box)
  /** Gives the picture of it, and where its title bar is there. */
  const lies = async (name, [x, y, nw, nh]) => {
    const full = nw === w && nh === h, want = full ? bar : movedTo(bar, [w, h], [nw, nh], z)
    const there = await p.wait(() => title() && near(title(), want, full ? 0 : 3), 4000), now = title()
    if (!finds.check(`${name}: the window shows ${full ? 'where it was' : "at its share of the game, in today's size for it"}`, there, `${show(now)}, not ${show(want)}; it was ${show(bar)} on ${w} x ${h}`) || !now) return
    await sleep(500)
    const { at, pic } = await look(name.replace(/\W+/g, '-'))
    if (at !== `${x} ${y}` || pic.w !== nw || pic.h !== nh) throw new NotReached(`the game is at ${at}, ${pic.w} x ${pic.h}, not at ${x} ${y}, ${nw} x ${nh}`)
    if (full) finds.check(`${name}: and lies there on the game too, to the pixel`, other(pic, first.pic, bar) < 0.05, `${Math.round(other(pic, first.pic, bar) * 100)} % of its title bar is other`)
    drawn(name, pic, whole())
    return { pic, now }
  }
  let page = null
  try {
    for (const [name, to] of [
      ['moved', [w - w2, h - h2 - bottom, w2, h2]],
      ['another shape', [40, 30, w2, h - 30 - bottom]],
      ['the whole screen again', [0, 0, w, h]]
    ]) {
      await p.overlay(false)
      await did(`place ${to.join(' ')}`)
      if (!finds.check(`${name}: the overlay opens`, await p.overlay(true) && await p.wait(whole, 4000))) continue
      await lies(name, to)
    }
    // The game goes elsewhere under an open overlay.
    const to = [Math.round((w - w2) / 2), Math.round((h - h2) / 2), w2, h2]
    await did(`place ${to.join(' ')}`)
    await p.overlay(true)
    await lies('moved under the open overlay', to)

    const spots = await shown(p, finds, whole, to)
    const back = async name => {
      finds.check(`${name}: the game is in front again`, await p.wait(() => p.front(), 4000))
      // Back in the game the first drawing says what is there: the toolbar.
      finds.check(`${name}: with the overlay shut`, await p.wait(() => p.place(O, 'row-grip'), 4000) && !whole(), names(p))
      if (!finds.check(`${name}: its key opens it again`, await p.overlay(true) && await p.wait(whole, 4000))) return
      return await lies(name, to)
    }
    // One that goes down right as the overlay opens is a game in fullscreen, and the overlay stays over that.
    await sleep(1200)
    await did('minimise')
    await away(p, finds, 'minimised', whole, spots)
    await did('restore')
    // Windows need not give it the front by itself.
    if (!await p.front()) await did('game')
    const up = await back('brought back')

    await did('other')
    await away(p, finds, 'another program in front', whole, spots, true)
    // Against the picture of it from just before, in a game of the same size.
    if (up) {
      const { pic } = await look('other'), share = other(pic, up.pic, up.now)
      finds.check('another program in front: nor in the picture', share > 0.1, `${Math.round(share * 100)} % of the title bar's place is other`)
    }
    await did('game')
    await back('back from the other program')

    // A site is a window of the browser's, that has to go along.
    await p.overlay(false)
    await did(`place 0 0 ${w} ${h}`)
    page = await withSite(p, ctx.game)
    for (const [name, at] of [['on the whole screen', [0, 0, w, h]], ['in the smaller game', to]]) {
      await did(`place ${at.join(' ')}`)
      await p.overlay(true)
      await sleep(1000)
      const pane = whole() && p.inside(O, whole(), 'beside'), site = siteIn((await look(`site-${name.replace(/\W+/g, '-')}`)).pic)
      const c = pane && site && cross(site, pane)
      finds.check(`${name}: the site is drawn in its own place`, c && near(c, site, 2) && site[2] * site[3] > pane[2] * pane[3] * 0.75, `${show(site)} in ${show(pane)}`)
    }
  } finally {
    page?.shut()
    // The parts after this one count on a game over the whole screen.
    for (const line of ['restore', 'game', `place 0 0 ${w} ${h}`]) await p.act(line).catch(() => {})
  }
  await p.overlay(true)
  await tapIn(p, LIB, 'site-close')
  await shutWindow(p, LIB)
}, { covers: ['overlay-on-the-game'] })

/** The settings each of these areas starts with. */
export const SETTINGS = {
  tools: all,
  bare: (c, game) => { all(c, game); c.widgets = c.widgets.filter(w => !['woke-campaign', 'woke-mechanics'].includes(w.wmType)) }
}
// That a site in a tool starts it, and how it ends after: site-without-the-page, trade-windows.mjs.
const needed = part('page-only-when-needed', 300, "With every tool switched on, the page of today's app isn't started: not with the app, not by any window from All tools but the guide's, a map checked by key or Ctrl + Space. Challenges, the first site of the start, does start the browser, for its guide alone: it lies over the overlay each time that opens, and ends some time after its window was shut, the overlay left open.", 'The guide itself, which this browser may not ask: real sites are in sites-in-tools. For a player it stays 5 minutes, here 20 s.', async (p, finds, ctx, s) => {
  const there = async () => { try { return (await p.pages()).some(t => t.type === 'page') } catch { return false } }
  finds.check('the app finds nothing that needs the page', s.log.some(l => l.includes('tools: nothing needs the page with no tool open')), s.log.filter(l => l.includes('needed with no tool open')).at(-1))
  await sleep(8000)
  finds.check("it isn't started with the app", !await there())
  const by = [], closed = []
  for (const t of EVERY.filter(t => (!t.game || t.game === ctx.game) && t.type !== 'woke-challenges')) {
    // By its whole name the jewel's price check comes first.
    if (!await openWindow(p, t.type, t.type === EYE ? 'watcher' : t.name)) { closed.push(t.name); await p.key('Escape'); continue }
    if (await there()) { by.push(t.name); break }
    await shutWindow(p, t.type)
  }
  finds.check('every tool opens from All tools', !closed.length, closed.join(', '))
  if (!finds.check('and none starts it', !by.length, by.join(', '))) return
  if (!await p.overlay(false)) throw new NotReached('the game is not in front')
  await p.item(ITEMS[ctx.game].map)
  await p.key('Alt+M')
  finds.check('a map is checked by key', await p.wait(() => !!windowOf(p, 'woke-map-check'), 6000), names(p))
  await sleep(2000)
  finds.check('and that starts it neither', !await there())
  if (!await p.overlay(false)) throw new NotReached('the game is not in front')
  await p.key('Ctrl+Space')
  finds.check('search opens by its key', await p.wait(() => !!searchUp(p), 6000), names(p))
  await sleep(2000)
  finds.check('nor does that', !await there())
  if (ctx.game !== 1) return
  // Its right side is a site. Until here nothing asked for one.
  const CHALLENGES = 'woke-challenges', last = () => p.since().filter(l => /tools: |a (site|key) in/.test(l)).slice(-4).join(' / ')
  for (let i = 0; i < 4 && !await p.front(); i++) { await p.key('Escape'); await sleep(400) }
  p.mark()
  await mustWindow(p, CHALLENGES, nameOf(CHALLENGES))
  finds.check('Challenges, whose guide is a site, starts the browser', await p.wait(there, 20000, 300), last())
  // The window for sites has an empty page of its own beside them, and a site starts as one too.
  let all = []
  const others = async () => { all = (await p.pages()).filter(t => t.type === 'page' && t.url !== 'about:blank').map(t => t.url); return all.length }
  await p.wait(others, 10000, 300)
  await sleep(1500)
  await others()
  finds.check('for the guide alone', all.length === 1 && !all[0].includes('woke.invalid') && p.said("tools: a window for sites opens, without today's page"), `${show(all)}; ${last()}`)
  // Escape in a page is told to the app by the page: one that lies under the overlay hears neither the click nor the key.
  const lies = async () => {
    const at = await spot(p, CHALLENGES, 'beside', 4000)
    if (!at) throw new NotReached(`no guide in the window: ${names(p)}`)
    await sleep(800)
    p.mark()
    await p.click([at[0] + at[2] / 2, at[1] + at[3] * 0.6])
    await sleep(300)
    await p.key('Escape')
    return await p.wait(() => p.said('a key in a site: Escape'), 2000) && await p.wait(() => p.front(), 3000)
  }
  let times = 0
  for (; times < 4 && await lies(); times++) if (!await p.overlay(true)) throw new NotReached("the overlay doesn't open")
  if (!finds.check('it lies over the overlay at first, and each of three times that was shut and opened', times === 4, `${times} times; ${last()}`)) return
  p.mark()
  await shutWindow(p, CHALLENGES)
  finds.check('its window shut and the overlay left open, the browser ends some time after', await p.wait(async () => p.said('tools: nothing needs the page any more, it ends') && !await there(), (ENDS + 10) * 1000, 300) && !await p.front(), last())
}, { covers: [] })

export default [
  ...tradeWindows,
  ...craftWindows,
  ...jewelWindows,
  ...marketWindows,
  { name: 'page-only-when-needed', page: true, start: 60000, open: open(() => ({ env: { WOKE_PAGE_ENDS: String(ENDS) } })), parts: [needed] },
  { name: 'tool-windows', page: true, start: 90000, open: open(() => ({})), parts: [others, link] },
  { name: 'tool-windows-bare', page: true, start: 90000, open: open(ctx => ({ change: c => SETTINGS.bare(c, ctx.game) })), parts: [campaign] },
  { name: 'tool-windows-over', page: true, start: 90000, open: open(() => ({})), parts: [over] },
  { name: 'tool-windows-sites', page: true, start: 90000, open: open(() => ({})), parts: [real] }
]
