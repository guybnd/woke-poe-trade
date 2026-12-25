// The tools' own windows: each one opened, used, shut and opened again, on saved
// answers and with what it keeps. More of them are in windows.mjs.
// The same parts are played on the page alone, in testing/e2e/native-windows-parts.spec.ts.
// How to write one: ../WRITING-PARTS.md; parts/loot-filter.mjs has a small whole one.
import fs from 'node:fs'
import http from 'node:http'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part, player, start } from '../player.mjs'
import { Picture, grown } from '../png.mjs'
import { sleep } from '../session.mjs'
import { ITEMS, config, page as settingsPage } from './settings-page.mjs'
import tradeWindows from './trade-windows.mjs'
import { SEARCHES, TRADES, mustWindow, says, shutWindow, tapIn, spot, windowOf, wordsIn } from './trades-read.mjs'
import { undoOnPage, wants } from './windows.mjs'

const show = v => JSON.stringify(v)
const flat = s => (s ?? '').replace(/\s+/g, ' ').trim()

/**
 * The tools of each game, with the name All tools has them under and something that is only there with its contents drawn. The guide, the run timer and the lab are in campaign.mjs.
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
const OWN = [TRADES, SEARCHES, 'woke-boss-runs']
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
const words = (p, type, selector) => p.js(`[...(${top(type)}?.querySelectorAll(${show(selector)}) ?? [])].filter(e => e.getClientRects().length).map(e => e.innerText.replace(/\\s+/g, ' ').trim())`)
/** A click on it, scrolled to first. */
async function tap (p, type, selector, said = null) {
  const there = await p.wait(() => p.js(`(() => { const e = [...(${top(type)}?.querySelectorAll(${show(selector)}) ?? [])].find(e => e.getClientRects().length && (${show(said)} === null || e.textContent.includes(${show(said)}))); e?.scrollIntoView({ block: 'nearest' }); return !!e })()`), 5000)
  if (!there) throw new NotReached(`${said ?? selector} isn't in ${type}: ${(await text(p, type)).slice(0, 300) || 'it shows nothing'}`)
  await sleep(250)
  return p.press(selector, type, said)
}
/** Its words typed into a field, in place of what stood there. */
async function write (p, type, selector, what) {
  await tap(p, type, selector)
  await p.key('Ctrl+A')
  await p.act(`type ${what}`)
  await sleep(500)
}
const valueOf = (p, type, selector) => p.js(`${top(type)}?.querySelector(${show(selector)})?.value ?? null`)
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
  // As poe.re and poe2.re have their result: the box, and the heading that gives the name.
  result: said => `<h1 class="page-header">Vendor Regex</h1><div class="rrb-result-text">${said}</div>`,
  // A site that changed its page: only its own Copy button is left.
  copy: said => `<h1>Another page</h1><button id="copy" style="position:fixed;left:30px;top:120px;width:300px;height:90px">Copy</button><script>copy.onclick = () => navigator.clipboard.writeText(${show(said)}).then(() => say('copied'), e => { const t = document.createElement('textarea'); t.value = ${show(said)}; document.body.append(t); t.select(); say(document.execCommand('copy') ? 'copied' : 'no copy: ' + e.message) })</script>`,
  // The challenge guide's headings, with their ticks.
  guide: () => ['Slay the first', 'Open the second', 'Find the third'].map((n, i) => `<h1 id="c${i + 1}"><span class="complete" data-challenge="${i + 1}" data-complete="no" onclick="this.dataset.complete = this.dataset.complete === 'yes' ? 'no' : 'yes'">&#9744;</span>${i + 1} ${n}</h1>`).join(''),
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
/** A tool's site shows one of these in place of its own. */
async function instead (p, s, type, url) {
  if (!await p.wait(() => p.js(`!!${top(type)}?.querySelector('webview')`), 5000)) throw new NotReached(`no site in ${type}`)
  await sleep(700)
  // The tool shuts its site when the app says that one is gone for good. Why is in the app's log.
  if (!await p.js(`!!${top(type)}?.querySelector('webview')`)) {
    throw new Error(`the app took the site away from ${type}: ${p.session.log.filter(l => /site in a tool|browser window/.test(l)).slice(-3).join('; ') || 'its log says nothing of it'}`)
  }
  s.pages.said.length = 0
  await p.js(`${top(type)}.querySelector('webview').src = ${show(url)}; 0`)
  if (!await p.wait(() => s.pages.said.includes('up'), 10000)) throw new NotReached(`the page of this PC never came up in ${type}`)
  await sleep(500)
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
    const s = await player(ctx, { run: 'tools', title: `Woke tools ${ctx.game}`, saved: true, change: c => all(c, ctx.game), ...o(ctx, own) })
    // A start on the same folder is another session: the page server stays the first one's.
    s.pages = own
    const { after } = s
    s.after = () => { own.shut(); after?.() }
    await allShut(s.player)
    return s
  } catch (e) { own.shut(); throw e }
}

// ---- the parts ----

const LIB = 'woke-regex-library', RE = 'woke-poe-re', MAPS = 'woke-map-mods', MARKET = 'woke-market-tracker', POB = 'woke-pob-builds', DECKS = 'woke-stacked-decks'
const listOf = (w, game) => (game === 2 ? w.poe2?.entries : w.entries) ?? []
const HOLDS = {
  1: { rare: ['Item', null], map: 'items/map-rare-t16.txt' },
  2: { rare: ['Item', null], map: 'poe2/RareWaystoneT15Corrupted.txt' }
}
const SITE = game => `https://www.pathofexile.com/${game === 2 ? 'trade2/search/poe2' : 'trade/search'}/Standard`
/** The item's own name in the text the game copies. */
const itsName = (ctx, file) => fs.readFileSync(path.join(ctx.repo, 'testing/fixtures', file), 'utf8').split(/\r?\n/).filter(Boolean)[2]

const others = part('other-tool-windows', 150, "Craft holds the item it was given from the price check, the search finds a unique and opens it, and Map check has the map's mods. Each comes back after it was shut.", 'What the numbers in them say.', async (p, finds, ctx) => {
  const ring = ITEMS[ctx.game].ring, name = itsName(ctx, ring)
  await p.overlay(false)
  await p.item(ring)
  await p.key('Ctrl+D')
  await p.tap('overlay', 'craft', 8000)
  if (finds.check('Craft opens from the price check', await p.wait(() => p.shows('woke-craft'), 6000))) {
    finds.check('with the item', await p.wait(async () => (await text(p, 'woke-craft', '[data-craft-card]')).includes(name), 6000), `${name}; it says ${(await text(p, 'woke-craft')).slice(0, 200)}`)
    if (await shut(p, finds, 'woke-craft')) {
      await p.overlay(false)
      await p.item(ring)
      await p.key('Alt+C')
      finds.check('Alt + C brings it back with the item', await p.wait(async () => await p.shows('woke-craft') && (await text(p, 'woke-craft', '[data-craft-card]')).includes(name), 6000), (await text(p, 'woke-craft')).slice(0, 200))
    }
  }
  await p.key('Escape')
  await p.overlay(false)

  const search = async () => { await p.key('Ctrl+Space'); return p.wait(() => p.shows('woke-search'), 6000) }
  if (finds.check('Ctrl + Space opens the search', await search())) {
    await p.act('type headhunter')
    finds.check('it finds Headhunter', await p.wait(async () => (await text(p, 'woke-search')).includes('Headhunter'), 6000), (await text(p, 'woke-search')).slice(0, 200))
    await sleep(600)
    finds.check('with its base', await p.wait(async () => /(Leather|Heavy) Belt/.test(await text(p, 'woke-search')), 3000), (await text(p, 'woke-search')).slice(0, 300))
    await p.key('Enter')
    const checked = () => p.places('overlay', 'words').some(w => w[0].includes('Headhunter'))
    finds.check('Enter opens its price check in place of the search', await p.wait(async () => checked() && !await p.shows('woke-search'), 6000), show(p.places('overlay', 'words').map(w => w[0]).slice(0, 12)))
    for (let i = 0; i < 4 && !await p.front(); i++) { await p.key('Escape'); await sleep(400) }
    finds.check('Escape goes back to the game', await p.front() && !await p.shows('woke-search'))
    finds.check('and it opens again', await search())
    for (let i = 0; i < 4 && !await p.front(); i++) { await p.key('Escape'); await sleep(400) }
  }

  await p.overlay(false)
  await p.item(HOLDS[ctx.game].map)
  const check = async () => { await p.key('Alt+M'); return p.wait(async () => await p.shows('woke-map-check') && /resist|damage|monster|player/i.test(await text(p, 'woke-map-check')), 6000) }
  if (finds.check("Alt + M shows the map's mods", await check(), (await text(p, 'woke-map-check')).slice(0, 200))) {
    const said = await text(p, 'woke-map-check')
    if (await shut(p, finds, 'woke-map-check')) {
      await p.overlay(false)
      await p.item(HOLDS[ctx.game].map)
      finds.check('and once more after it was shut', await check() && await text(p, 'woke-map-check') === said, (await text(p, 'woke-map-check')).slice(0, 200))
    }
  }
  await p.key('Escape')
}, { covers: ['other-tool-windows'] })

const campaign = part('other-tool-windows/campaign', 120, "Campaign opens its page of the settings, and League mechanics its window with the prices, for a new player and with an entry in the settings that says nothing but which tool it is.", '', async (p, finds, ctx, s) => {
  const both = async (p, how) => {
    for (let n = 1; n <= 2; n++) {
      finds.check(`${how}: Campaign opens its page, time ${n}`, await p.open('settings', 'campaign') && await p.wait(async () => /campaign/i.test(await text(p, 'settings', '[data-page-head]')), 4000), await text(p, 'settings', '[data-page-head]'))
      finds.check(`${how}: the page has its switches, time ${n}`, await count(p, 'settings', 'main [role="switch"], main input, main button') > 2, (await text(p, 'settings', 'main')).slice(0, 200))
      await p.tidy()
      const up = await p.open('woke-mechanics', nameOf('woke-mechanics'))
      finds.check(`${how}: League mechanics opens, time ${n}`, up && await p.wait(async () => await count(p, 'woke-mechanics', '[data-mech]') > 3, 5000), (await text(p, 'woke-mechanics')).slice(0, 200))
      if (up) await shut(p, finds, 'woke-mechanics')
    }
  }
  await both(p, 'a new player')
  const bare = ['woke-campaign', 'woke-mechanics']
  const after = await ctx.again({ before: folder => {
    const file = path.join(folder, 'apt-data/config.json'), c = JSON.parse(fs.readFileSync(file, 'utf8'))
    c.widgets = [...c.widgets.filter(w => !bare.includes(w.wmType)), ...bare.map((wmType, i) => ({ wmId: 900 + i, wmType, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['uninitialized'] }))]
    fs.writeFileSync(file, show(c))
  } })
  await both(after, 'an entry with nothing but its type filled in')
  const now = await after.wait(() => bare.map(t => keptOf(s, t)).every(w => typeof w?.wmId === 'number'), 7000, 200)
  finds.check('the entries were filled in, each with a number of its own', now && new Set(config(s).widgets.map(w => w.wmId)).size === config(s).widgets.length, show(bare.map(t => keptOf(s, t)?.wmId)))
}, { covers: ['other-tool-windows/campaign'] })

const regex = part('regex-and-search-tools', 170, 'A search added to the Regex library is found, sent to the game as Ctrl + F, paste and Enter once, removed and brought back. A trade link added in the settings opens in Trade searches. Two map mods make a search that is copied.', 'The trade site itself isn\'t asked for anything: only that the link counts as opened.', async (p, finds, ctx, s) => {
  const has = async name => (await words(p, LIB, '[data-row^="s:"]')).some(r => r.includes(name))
  await p.must(LIB, nameOf(LIB))
  await tap(p, LIB, '[data-qa="regex-new"]')
  await write(p, LIB, '[data-qa="regex-name"] input', 'Woke test rings')
  await write(p, LIB, '[data-qa="regex-text"] input', 'rare.*ring')
  await tap(p, LIB, '[data-qa="regex-save"]')
  finds.check('the new search is in the list', await p.wait(() => has('Woke test rings'), 3000), show((await words(p, LIB, '[data-row^="s:"]')).slice(0, 8)))
  finds.check('and in the settings file', await kept(p, s, LIB, w => listOf(w, ctx.game).some(e => e.name === 'Woke test rings' && e.text === 'rare.*ring')), show(listOf(keptOf(s, LIB) ?? {}, ctx.game).map(e => e.name).slice(-3)))
  const before = await count(p, LIB, '[data-row^="s:"]')
  await write(p, LIB, 'input[type="search"]', 'woke test')
  finds.check('a filter leaves only that one', await p.wait(async () => await count(p, LIB, '[data-row^="s:"]') === 1 && has('Woke test rings'), 3000) && before > 1, `${before}, then ${await count(p, LIB, '[data-row^="s:"]')}`)

  await p.got()
  await tap(p, LIB, '[data-row^="s:"] button.w-focusable', 'Woke test rings')
  await sleep(1500)
  const got = await p.got()
  finds.check('a click on it: the game gets Ctrl + F, the text and Enter, once', got === 'Ctrl+F paste[rare.*ring] Enter', got || 'nothing')
  finds.check('and has the keyboard', await p.front())

  await p.must(LIB, nameOf(LIB))
  if (!await has('Woke test rings')) throw new NotReached('the search is not in the list any more')
  const row = await p.box('[data-row^="s:"]', LIB, 'Woke test rings')
  await p.act(`move ${middle(row).map(Math.round).join(' ')}`)
  await p.press('[data-row^="s:"] [data-qa="regex-remove"]', LIB)
  await p.act('move 5 5')
  finds.check('its bin takes it out', await p.wait(async () => !await has('Woke test rings'), 3000))
  const undo = await p.wait(() => undoOnPage(p), 3000)
  if (finds.check('a note with Undo comes', undo, show(await p.js(`[...document.querySelectorAll('[role="status"]')].map(e => e.innerText.replace(/\\s+/g, ' ').trim())`)))) {
    await p.click(middle(undo))
    finds.check('Undo brings it back', await p.wait(() => has('Woke test rings'), 3000))
  }
  await write(p, LIB, 'input[type="search"]', 'x')
  await p.key('Back')
  await shut(p, finds, LIB)

  // Trade searches: a link goes in on its page of the settings.
  const link = `${SITE(ctx.game)}/WokeTest1`
  // Settings has its own button on the toolbar, so All tools doesn't list it.
  await settingsPage(p, 'Trade searches')
  await tap(p, 'settings', 'button.btn', 'Add')
  await sleep(400)
  const last = selector => `(() => { const e = [...${top('settings')}.querySelectorAll(${show(selector)})].at(-1); e?.scrollIntoView({ block: 'center' }); const r = e?.getBoundingClientRect(), z = devicePixelRatio; return r ? [r.x * z, r.y * z, r.width * z, r.height * z].map(Math.round) : null })()`
  for (const [selector, what] of [['input[placeholder*="pathofexile.com/trade"]', link], ['input[placeholder="name"]', 'Woke test link']]) {
    const at = await p.wait(() => p.js(last(selector)), 3000)
    if (!at) throw new NotReached(`no ${selector} on the page of Trade searches`)
    await sleep(200)
    await p.click(middle(await p.js(last(selector))))
    await p.key('Ctrl+A')
    await p.act(`type ${what}`)
    await sleep(300)
  }
  await p.key('Tab')
  await p.tidy()
  finds.check('the link is in the settings file', await kept(p, s, SEARCHES, w => listOf(w, ctx.game).some(e => e.name === 'Woke test link' && e.url === link)))
  // The page alone (native-windows-parts.spec.ts) has no window of the app's own.
  if (!ctx.pageAlone) {
    await mustWindow(p, SEARCHES, 'trade searches')
    const id = keptOf(s, SEARCHES) && listOf(keptOf(s, SEARCHES), ctx.game).find(e => e.name === 'Woke test link')?.id
    finds.check('the link is in Trade searches', await spot(p, SEARCHES, `saved-${id}`, 5000) && says(p, SEARCHES, 'Woke test link'), wordsIn(p, windowOf(p, SEARCHES)).join(', '))
    // A test start asks no page of the trade site: that it opens there is counted, and the site stays by hand.
    await tapIn(p, SEARCHES, `saved-${id}`)
    finds.check('a click on it opens it, once', await kept(p, s, SEARCHES, w => listOf(w, ctx.game).find(e => e.id === id)?.openCount === 1))
    finds.check('Trade searches shuts', await shutWindow(p, SEARCHES))
  }

  // Map mods: two mods rated make a search for the game's box.
  await p.must(MAPS, nameOf(MAPS))
  const code = `[data-testid="${ctx.game === 2 ? 'poe2-stash-search' : 'map-stash-search'}"]`
  const search = () => text(p, MAPS, `${code} code`)
  if (!await p.wait(async () => await count(p, MAPS, code) === 1, 5000)) throw new NotReached(`no search box in Map mods: ${(await text(p, MAPS)).slice(0, 200)}`)
  const start = await search()
  for (let i = 0; i < 2; i++) await tap(p, MAPS, '[data-map-rate="ok"]')
  await p.act('move 5 5')
  finds.check('two mods rated Bad change the search', await p.wait(async () => await search() !== start && (await search()).length > 3, 3000), `${start}, then ${await search()}`)
  await tap(p, MAPS, `${code} button`, 'Copy')
  await sleep(500)
  const copied = await search()
  await tap(p, MAPS, 'input[type="search"], input.w-field')
  await p.key('Ctrl+A')
  await p.key('Ctrl+V')
  const pasted = await p.wait(() => p.js('document.activeElement?.value || null'), 1500)
  finds.check('Copy puts that search on the clipboard', pasted === copied, `the box says ${copied}, the clipboard ${pasted}`)
  await p.key('Ctrl+A')
  await p.key('Delete')
}, { covers: ['regex-and-search-tools'] })

const save = part('save-from-poe-re', 100, "What the regex site has built is saved to the Regex library with Save to library, and also when only the site's own Copy button is left.", 'The site is a page of this PC with the same result box, not poe.re or poe2.re.', async (p, finds, ctx, s) => {
  await p.must(LIB, nameOf(LIB))
  await p.press('[data-qa="regex-poe-re"]', LIB)
  if (!await p.wait(() => p.shows(RE), 5000)) throw new NotReached("the site's window didn't open")
  const saves = async (name, said) => {
    await p.press('[data-qa="poe-re-save"]', RE)
    if (!finds.check(`${name}: it asks for a name`, await p.wait(async () => await count(p, RE, '[data-qa="poe-re-save-form"]') === 1, 3000))) return
    const shown = await text(p, RE, '[data-qa="poe-re-save-form"]')
    finds.check(`${name}: and shows the text`, shown.includes(said), shown)
    await write(p, RE, '[data-qa="poe-re-name"] input', name)
    await tap(p, RE, '[data-qa="poe-re-confirm"]')
    finds.check(`${name}: it is in the settings file`, await kept(p, s, LIB, w => listOf(w, ctx.game).some(e => e.name === name && e.text === said)), show(listOf(keptOf(s, LIB) ?? {}, ctx.game).slice(-2)))
    finds.check(`${name}: and in the library's window`, await p.wait(async () => await count(p, LIB, '[data-row^="s:"]', name) === 1, 3000), show((await words(p, LIB, '[data-row^="s:"]')).slice(0, 8)))
  }
  await instead(p, s, RE, s.pages.url('result', '', '/vendor'))
  await p.press('[data-qa="poe-re-save"]', RE)
  await sleep(1200)
  finds.check('with nothing built it saves nothing', await count(p, RE, '[data-qa="poe-re-save-form"]') === 0)
  await instead(p, s, RE, s.pages.url('result', 'woke.*boots', '/vendor'))
  await saves('From the box', 'woke.*boots')
  await instead(p, s, RE, s.pages.url('copy', 'woke.*gloves'))
  const at = await p.box('webview', RE), z = ctx.screen.dpi / 96
  await p.click([at[0] + 120 * z, at[1] + 160 * z])
  if (!await p.wait(() => s.pages.said.includes('copied'), 3000)) throw new NotReached(`the page copied nothing: ${show(s.pages.said)}`)
  await saves('From the clipboard', 'woke.*gloves')
}, { covers: ['save-from-poe-re'] })

const market = part('market', 130, "The Market has the saved answers' prices, sorts them both ways, finds one by its name with its tooltip. One put on the watchlist is there after a restart, and its row there opens to set an alert.", 'Only the first list of prices is looked at. How a graph looks is in the picture.', async (p, finds, ctx, s) => {
  const rows = p => words(p, MARKET, '.w-row:not(.w-row--head)')
  const of = r => /^(.*?)\s/.exec(`${r} `)[1]
  const drawn = async (p, more = 3) => p.wait(async () => (await rows(p)).length > more, 9000)
  await p.must(MARKET, nameOf(MARKET))
  if (!finds.check('it has prices', await drawn(p) && (await rows(p)).filter(r => /\d/.test(r)).length > (await rows(p)).length * 0.8, show((await rows(p)).slice(0, 5)))) return
  const saved = answers(ctx)
  const known = (await rows(p)).filter(r => [...saved.keys()].some(n => r.startsWith(n)))
  finds.check("its names are the saved answers'", known.length > (await rows(p)).length * 0.8, `${known.length} of ${(await rows(p)).length}`)

  const heads = await words(p, MARKET, '.w-row--head button')
  const name = heads.find(h => /name|currency|item/i.test(h)) ?? heads[0]
  if (!name) throw new NotReached('no head of a column to sort by')
  const names = async () => (await rows(p)).map(r => r.replace(/[\d.,].*$/, '').trim())
  const down = l => l.every((n, i) => !i || l[i - 1].localeCompare(n, 'en') >= 0), up = l => l.every((n, i) => !i || l[i - 1].localeCompare(n, 'en') <= 0)
  const was = await names()
  await tap(p, MARKET, '.w-row--head button', name)
  await sleep(500)
  const once = await names()
  await tap(p, MARKET, '.w-row--head button', name)
  await sleep(500)
  const twice = await names()
  finds.check(`a click on ${name} sorts by it, a second the other way round`, (up(once) && down(twice)) || (down(once) && up(twice)), `${show(was.slice(0, 4))}, ${show(once.slice(0, 4))}, ${show(twice.slice(0, 4))}`)

  const want = twice.find(n => n.length > 6) ?? twice[0]
  await write(p, MARKET, 'input[type="search"]', want)
  finds.check('the search leaves what has those words', await p.wait(async () => { const n = await names(); return n.length > 0 && n.length < twice.length && n.every(x => x.toLowerCase().includes(want.toLowerCase())) }, 3000), `${want}: ${show((await names()).slice(0, 5))}`)

  await tap(p, MARKET, '.w-row:not(.w-row--head)', want)
  finds.check('its tooltip has the name and the price', await p.wait(async () => { const t = await p.js(`[...document.querySelectorAll('[role="tooltip"]')].map(e => e.innerText).join(' ')`); return t.includes(want) && /\d/.test(t) }, 3000))
  await p.keep('market')
  // Watch is in the row's right-click menu.
  await p.act(`right ${middle(await p.box('.w-row:not(.w-row--head)', MARKET, want)).map(Math.round).join(' ')}`)
  const item = await p.wait(() => p.box('[data-layer-menu] [role="menuitem"]', undefined, 'Watch'), 3000)
  if (!finds.check('a right click on it has Watch in its menu', item, want)) return
  await p.click(middle(item))
  const watch = w => (ctx.game === 2 ? w.poe2?.watchlist : w.watchlist) ?? []
  finds.check('its tab counts it', await p.wait(async () => /1/.test((await words(p, MARKET, '[role="tab"][data-tab="watchlist"]'))[0] ?? ''), 3000), show(await words(p, MARKET, '[role="tab"]')))
  // The tool's own changes are saved when the overlay closes.
  await p.overlay(false)
  await sleep(600)
  await p.overlay(true)
  finds.check('that puts it on the watchlist', await kept(p, s, MARKET, w => watch(w).some(e => e.name === want)), show(watch(keptOf(s, MARKET) ?? {})))

  const p2 = await ctx.again()
  await p2.must(MARKET, nameOf(MARKET))
  await tap(p2, MARKET, '[role="tab"][data-tab="watchlist"]')
  finds.check('after a restart it is still there', await p2.wait(async () => (await rows(p2)).some(r => r.includes(want)), 6000), `${want}: ${show((await rows(p2)).slice(0, 5))}`)
  await tap(p2, MARKET, '.w-row [data-alert-chips]')
  finds.check('and its alert can be set there', await p2.wait(async () => await count(p2, MARKET, '[data-alert-editor] input') === 2, 2000))
}, { covers: ['market'] })
/** The names in the saved answers the Market's first list is made of: the file crates/net/src/saved.rs answers with. */
function answers (ctx) {
  const at = path.join(ctx.repo, 'testing/fixtures'), out = new Map()
  if (ctx.game === 1) {
    const d = JSON.parse(fs.readFileSync(path.join(at, 'native/overviews.json'), 'utf8'))
    for (const o of [...d.currencyOverviews, ...d.itemOverviews]) for (const l of o.lines) out.set(l.name, l.chaos)
  } else for (const f of fs.readdirSync(path.join(at, 'poe2-ninja'))) {
    const d = JSON.parse(fs.readFileSync(path.join(at, 'poe2-ninja', f), 'utf8'))
    for (const i of [...d.items ?? [], ...d.core?.items ?? [], ...d.lines ?? []]) if (i.name) out.set(i.name, i.primaryValue ?? 0)
  }
  return out
}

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

const BUILDS = { 1: { from: 'pob', docs: 'Path of Building', name: 'Showcase' }, 2: { from: 'pob-poe2', docs: 'Path of Building (PoE2)', name: 'Hollow Form Monk' } }
const folder = (user, game) => path.join(user, 'Documents', BUILDS[game].docs, 'Builds')
const building = part('path-of-building-files', 90, "The builds of the game's own Path of Building folder are listed. One that is open is read again when Path of Building saves it, and a new file and a new folder show.", 'Path of Building itself: opening a build in it is by hand.', async (p, finds, ctx, s) => {
  const { name, from } = BUILDS[ctx.game], at = folder(s.user ?? path.join(s.kept, 'user'), ctx.game), file = path.join(at, `${name}.xml`)
  if (!fs.existsSync(file)) throw new NotReached(`no build at ${file}`)
  const rows = () => words(p, POB, '[data-row^="s:"]')
  await p.must(POB, nameOf(POB))
  const mine = fs.readdirSync(path.join(ctx.repo, 'testing/fixtures', from)).filter(f => f.endsWith('.xml')).map(f => f.slice(0, -4))
  finds.check('all of them are listed', await p.wait(async () => { const r = await rows(); return mine.every(m => r.some(x => x.includes(m))) }, 6000), `${show(mine)}; there ${show(await rows())}`)
  await tap(p, POB, '[data-row^="s:"]', name)
  const detail = () => p.js(`[...document.querySelectorAll('#overlay-window [data-w-panel]')].map(e => e.innerText).find(t => t.includes('Open in PoB'))?.replace(/\\s+/g, ' ') ?? ''`)
  const was = fs.readFileSync(file, 'utf8'), level = /<Build[^>]*\blevel="(\d+)"/.exec(was)?.[1]
  if (!level) throw new NotReached(`${name} has no level in its file`)
  const inRow = async n => (await rows()).some(r => r.includes(name) && new RegExp(`\\blvl ${n}\\b`).test(r))
  finds.check('the list has its level', await inRow(level), show(await rows()))
  finds.check('the one that was clicked shows', await p.wait(async () => (await detail()).includes(name), 6000), (await detail()).slice(0, 300))
  await p.keep('build')
  // As Path of Building writes it, while the player is away in it: the whole file anew.
  await p.overlay(false)
  fs.writeFileSync(file, was.replace(/(<Build[^>]*\blevel=")\d+"/, '$137"'))
  fs.mkdirSync(path.join(at, 'Woke folder'))
  fs.writeFileSync(path.join(at, 'Woke folder', 'Woke new build.xml'), was)
  await sleep(500)
  await p.overlay(true)
  finds.check('saved outside with another level, that one shows', await p.wait(() => inRow(37), 8000, 200), show(await rows()))
  finds.check('and it is still open', (await detail()).includes(name), (await detail()).slice(0, 200))
  const there = async n => (await words(p, POB, '[data-row]')).some(r => r.includes(n))
  finds.check('a new folder shows', await p.wait(() => there('Woke folder'), 5000), show(await words(p, POB, '[data-row]')))
  if (!await there('Woke new build')) await tap(p, POB, '[data-row]', 'Woke folder')
  finds.check('with the new build in it', await p.wait(() => there('Woke new build'), 5000), show(await words(p, POB, '[data-row]')))
}, { covers: ['path-of-building-files'] })

const deck = part('stacked-decks', 120, "The session's cards with the saved prices, the dearest first. A price of your own moves its card, and both hold after the window was shut and after a restart.", 'The past sessions.', async (p, finds, ctx, s) => {
  s.lines(': Card drawn from the deck: <divination>{The Doctor}', ': Card drawn from the deck: <divination>{Rain of Chaos}', ': Card drawn from the deck: <divination>{The Nurse}')
  await p.must(DECKS, nameOf(DECKS))
  const cards = p => p.js(`[...(${top(DECKS)}?.querySelectorAll('[data-deck="card"], [data-deck="cheap-card"]') ?? [])].map(e => e.innerText.replace(/\\s+/g, ' ').trim())`)
  if (!finds.check('the cards are there', await p.wait(async () => (await cards(p)).length + await count(p, DECKS, '[data-deck="cheap"]') > 1, 8000), show(await cards(p)))) return
  const at = async (p, n) => (await cards(p)).findIndex(c => c.includes(n))
  finds.check('The Doctor has its price, and comes first', /\d/.test((await cards(p))[0].replace(/×\d+/, '')) && await at(p, 'The Doctor') === 0, show(await cards(p)))
  await p.keep('decks')
  if (await count(p, DECKS, '[data-deck="cheap"][aria-expanded="false"]')) await tap(p, DECKS, '[data-deck="cheap"]')
  await sleep(500)
  // Yours for the cheapest: more than The Doctor.
  const price = await p.js(`(() => { const e = [...${top(DECKS)}.querySelectorAll('[data-deck="card"], [data-deck="cheap-card"]')].find(e => e.innerText.includes('Rain of Chaos')), b = [...(e?.querySelectorAll('button') ?? [])].find(b => /\\d|[—–-]/.test(b.innerText)); b?.scrollIntoView({ block: 'nearest' }); const r = b?.getBoundingClientRect(), z = devicePixelRatio; return r ? [r.x * z, r.y * z, r.width * z, r.height * z].map(Math.round) : null })()`)
  if (!price) throw new NotReached(`no price to click beside Rain of Chaos: ${show(await cards(p))}`)
  await p.click(middle(price))
  if (!finds.check('a click on its price opens a box', await p.wait(() => p.js(`document.activeElement?.getAttribute('aria-label')?.startsWith('Your price for one Rain of Chaos') ?? false`), 2000))) return
  await p.key('Ctrl+A')
  await p.act('type 90000')
  await p.key('Enter')
  finds.check('with a price of yours it comes first', await p.wait(async () => await at(p, 'Rain of Chaos') === 0, 3000), show(await cards(p)))
  finds.check('and the settings file has it', await kept(p, s, DECKS, w => w.session?.edits?.['Rain of Chaos']?.each === 90000), show(keptOf(s, DECKS)?.session?.edits))
  const now = await cards(p)
  await shut(p, finds, DECKS)
  await p.must(DECKS, nameOf(DECKS))
  finds.check('shut and opened it is the same', await p.wait(async () => show(await cards(p)) === show(now) || await at(p, 'Rain of Chaos') === 0, 4000), show(await cards(p)))
  const p2 = await ctx.again()
  await p2.must(DECKS, nameOf(DECKS))
  finds.check('and after a restart', await p2.wait(async () => await at(p2, 'Rain of Chaos') === 0 && await at(p2, 'The Doctor') > 0, 8000), show(await cards(p2)))
}, { covers: ['stacked-decks'] })

/** Each: what is done in it, and what has to be there of it after a restart. */
const EIGHT = {
  'woke-lab-gems': {
    use: async (p, finds, s, t) => {
      await tap(p, t, '[data-lab-switch="skip-thin"]')
      await tap(p, t, '[role="tab"]', 'Specific gem')
      finds.check('Lab gems: the other tab shows', await p.wait(() => p.js(`${top(t)}.querySelector('[role="tab"][aria-selected="true"]')?.textContent.includes('Specific gem') ?? false`), 2000))
    },
    still: async (p, t) => await p.js(`${top(t)}.querySelector('[role="tab"][aria-selected="true"]')?.textContent.includes('Specific gem') ?? false`)
  },
  'woke-disenchant': {
    use: async (p, finds, s, t) => {
      const rows = () => count(p, t, '.w-row:not(.w-row--head)')
      await p.wait(async () => await rows() > 3, 9000)
      const had = await rows(), name = (await p.js(`[...${top(t)}.querySelectorAll('button[aria-label^="Bought "], button[title^="Bought "]')].map(b => (b.getAttribute('aria-label') || b.title).slice(7))[0] ?? null`))
      if (!name) throw new NotReached('no row to tick in Disenchant')
      s.ticked = name
      await tap(p, t, `button[aria-label="Bought ${name}"], button[title="Bought ${name}"]`)
      finds.check('Disenchant: a tick counts', await p.wait(async () => await count(p, t, 'button', 'ticked') + await p.js(`[...${top(t)}.querySelectorAll('button')].filter(b => /Clear 1 ticked/.test((b.getAttribute('aria-label') || '') + b.title + b.textContent)).length`) > 0, 3000))
      await write(p, t, 'input[placeholder="Unique or base"]', name)
      finds.check('Disenchant: its filter leaves that one', await p.wait(async () => { const n = await rows(); return n > 0 && n < had }, 3000), `${had}, then ${await rows()}`)
    },
    still: (p, t) => p.js(`[...${top(t)}.querySelectorAll('button')].some(b => /Clear 1 ticked/.test((b.getAttribute('aria-label') || '') + b.title + b.textContent))`)
  },
  'woke-soul-cores': {
    use: async (p, finds, s, t) => {
      s.core = await p.wait(() => p.js(`${top(t)}.querySelector('[data-soul-core][aria-pressed="false"]')?.dataset.soulCore ?? null`), 5000)
      if (!s.core) throw new NotReached('no other core to pick')
      await tap(p, t, `[data-soul-core="${s.core}"]`)
      await tap(p, t, '[data-soul-pays-only]')
      finds.check('Soul cores: the other core is picked', await p.wait(() => p.js(`${top(t)}.querySelector('[data-soul-core="${s.core}"]').getAttribute('aria-pressed') === 'true'`), 2000))
    },
    still: (p, t, s) => p.js(`${top(t)}.querySelector('[data-soul-core="${s.core}"]')?.getAttribute('aria-pressed') === 'true'`)
  },
  'woke-wickerman': {
    use: async (p, finds, s, t) => {
      const rows = () => count(p, t, '[data-woke-wickerman-row]')
      await p.wait(async () => await rows() > 3, 9000)
      const had = await rows()
      await write(p, t, 'input[placeholder^="Filter by Viscera"]', 'warden')
      finds.check('Wickerman: the filter leaves what fits', await p.wait(async () => { const n = await rows(); return n > 0 && n < had }, 3000), `${had}, then ${await rows()}`)
      await p.key('Ctrl+A'); await p.key('Delete')
      finds.check('Wickerman: and all are back without it', await p.wait(async () => await rows() === had, 3000), String(await rows()))
    },
    still: async (p, t) => await count(p, t, '[data-woke-wickerman-row]') > 3
  },
  'woke-scrying': {
    use: async (p, finds, s, t) => {
      const seg = '.w-seg button', on = () => p.js(`[...${top(t)}.querySelectorAll('${seg}')].find(b => b.getAttribute('aria-pressed') === 'true')?.innerText.trim() ?? null`)
      await p.wait(async () => await count(p, t, '[data-qa="scry-row"]') > 1, 9000)
      const first = await words(p, t, '[data-qa="scry-row"]')
      if (first.length < 2) throw new NotReached(`no list of maps in Scrying: ${(await text(p, t)).slice(0, 200)}`)
      const other = await p.js(`[...${top(t)}.querySelectorAll('${seg}')].find(b => b.getAttribute('aria-pressed') !== 'true')?.innerText.trim() ?? null`)
      await tap(p, t, seg, other)
      s.sort = other
      finds.check('Scrying: another order is picked', await p.wait(async () => await on() === other, 2000), `${other}, on is ${await on()}`)
      await tap(p, t, '[data-qa="scry-row"]:nth-of-type(n+3), [data-qa="scry-row"]')
      finds.check('Scrying: a click on a map shows it', /Card value/i.test(await text(p, t, '[data-qa="scry-detail"]')), (await text(p, t, '[data-qa="scry-detail"]')).slice(0, 120))
    },
    still: (p, t, s) => p.js(`[...${top(t)}.querySelectorAll('.w-seg button')].find(b => b.getAttribute('aria-pressed') === 'true')?.innerText.trim() === ${show(s.sort)}`)
  },
  'woke-challenges': {
    use: async (p, finds, s, t) => {
      await instead(p, s, t, s.pages.url('guide'))
      const row = '[title="Mark as done"], [title="Mark as not done"]'
      if (!finds.check("Challenges: the guide's three are listed", await p.wait(async () => await count(p, t, row) === 3, 6000), (await text(p, t)).slice(0, 200))) return
      await tap(p, t, '[title="Mark as done"]')
      await p.act('move 5 5')
      finds.check('Challenges: a tick is counted', await p.wait(async () => /^1\b/.test(await text(p, t, '[data-challenges-progress]')), 4000), await text(p, t, '[data-challenges-progress]'))
      await write(p, t, 'input[placeholder="Filter challenges"]', 'second')
      finds.check('Challenges: the filter leaves one', await p.wait(async () => await count(p, t, row) === 1, 3000), String(await count(p, t, row)))
      // The tool's own note of it is saved as the overlay shuts.
      await p.overlay(false)
      await sleep(600)
      await p.overlay(true)
    },
    // The guide's own page keeps the ticks, and here it is another page: what the tool noted is in the settings.
    still: async (p, t, s) => keptOf(s, t)?.summary?.done === 1 && keptOf(s, t).summary.total === 3
  },
  'woke-scarab-flip': {
    use: async (p, finds, s, t) => {
      const how = () => p.js(`[...${top(t)}.querySelectorAll('button[aria-pressed]')].map(b => [b.innerText.trim(), b.getAttribute('aria-pressed')])`)
      s.method = (await p.wait(async () => (await how()).find(b => b[1] === 'false'), 6000))?.[0]
      if (!s.method) throw new NotReached(`Flips has no second way to pick: ${(await text(p, t)).slice(0, 200)}`)
      await tap(p, t, 'button[aria-pressed]', s.method)
      finds.check(`Flips: ${s.method} is picked`, await p.wait(async () => (await how()).some(b => b[0] === s.method && b[1] === 'true'), 2000), show(await how()))
    },
    still: (p, t, s) => p.js(`[...${top(t)}.querySelectorAll('button[aria-pressed="true"]')].some(b => b.innerText.trim() === ${show(s.method)})`)
  },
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
const eight = part('poe-1-tool-windows', 300, 'Each of the eight tools only PoE 1 has is used once: a filter, an order, a tick, a tab. What was picked is there after it was shut and after a restart.', "What their numbers say. The guide of Challenges is a page of this PC, and its own ticks are the guide's to keep.", async (p, finds, ctx, s) => {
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

/** The real sites: only with --live, signed in nowhere. The first is the one whose keys are tried. */
const SITES = { 1: 'https://poe.re/', 2: 'https://poe2.re/' }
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
const real = part('sites-in-tools', 150, "The regex site and, in PoE 1, the challenge guide come up in their tools as pages of their own, with one of our windows over them. With the keyboard in the site Escape, Ctrl + W and Shift + Space each go back to the game.", 'The trade site and the wiki: the trade site is never asked by a script. What the sites themselves show is in the pictures.', async (p, finds, ctx) => {
  await p.must(LIB, nameOf(LIB))
  await p.press('[data-qa="regex-poe-re"]', LIB)
  if (!await p.wait(() => p.shows(RE), 5000)) throw new NotReached("the site's window didn't open")
  const up = async host => (await p.pages()).find(t => { try { return new URL(t.url).host === host } catch { return false } })
  const host = new URL(SITES[ctx.game]).host
  if (!finds.check(`${host} is a page of its own`, await p.wait(() => up(host), 20000, 300), show((await p.pages()).map(t => t.url).slice(0, 8)))) return
  await sleep(2500)
  await loaded(await up(host), host)
  finds.check('and has a title', !!(await up(host)).title, (await up(host)).title)
  const site = await p.box('webview', RE)
  const bare = await p.shot('real-site')
  finds.check('it is drawn, more than one colour', bare.share(site, (r, g, b) => r > 240 && g > 240 && b > 240).share < 0.98 && bare.share(site, (r, g, b) => r + g + b < 24).share < 0.98)
  await p.moveTo(LIB, site[0] + 80, site[1] + 80)
  const lib = await p.box('.w-surface', LIB), over = (await p.shot('real-site-under')).changed(bare, lib)
  finds.check('our window lies over it', over.share > 0.3, `${Math.round(over.share * 100)} % of its place changed`)
  await p.keep('real-site-under')
  await shut(p, finds, LIB)
  for (const k of ['Escape', 'Ctrl+W', 'Shift+Space']) {
    await p.overlay(true)
    if (!await p.wait(() => p.shows(RE), 3000)) { finds.check(`the site is there for ${k}`, false); continue }
    await sleep(400)
    const at = await p.box('webview', RE)
    // Its empty edge: a click that picks nothing.
    await p.click([at[0] + at[2] - 30, at[1] + at[3] - 30])
    if (!finds.check(`the overlay has the keyboard before ${k}`, !await p.front())) continue
    await p.key(k)
    finds.check(`${k} on the site goes back to the game`, await p.wait(() => p.front(), 2500))
  }
  if (ctx.game === 1) {
    await p.must('woke-challenges', nameOf('woke-challenges'))
    finds.check('the challenge guide is a page of its own', await p.wait(() => up('craniumviolence.github.io'), 20000, 300), show((await p.pages()).map(t => t.url).slice(0, 8)))
    await sleep(2500)
    await loaded(await up('craniumviolence.github.io'), 'craniumviolence.github.io')
    finds.check('and its challenges are listed', await p.wait(async () => await count(p, 'woke-challenges', '[title="Mark as done"], [title="Mark as not done"]') > 5, 15000, 300))
    await p.keep('real-guide')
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
/** The stand-in moved, sized, minimised and behind another program. The library's title bar is what is measured: it's solid, and drawn by the page. */
const over = part('overlay-on-the-game', 200, "With the game moved, made smaller, given another shape and moved while the overlay is open, the page is as big as the game, a tool lies at the same share of the game and has the size its panels have at that height, both as in today's app, and it's drawn where the page says. At the first size again it's the same to the pixel. Minimised or with another program in front nothing of it is left, and back in the game the overlay opens with the tool as it was.", 'A second screen and a screen of another scale: the script has one screen.', async (p, finds, ctx) => {
  const did = async line => { const told = await p.act(line); if (told !== 'true') throw new NotReached(`${line}: ${told}`) }
  /** A picture of the game's window wherever it is: `at` its corner on the screen. */
  const look = async name => {
    const file = `${ctx.name}-over-${name}`.replace(/[^\w-]/g, '_'), at = await p.act(`shot ${file}`)
    if (at === 'none') throw new NotReached(`no picture ${name} to measure`)
    return { at, pic: Picture.read(path.join(p.shots, `${file}.png`)) }
  }
  /** The library's title bar painted over for one picture: where the page says that paint is, and where the picture has it. */
  const marked = async name => {
    const says = await p.js(`(() => { const bar = ${top(LIB)}.querySelector('[data-widget-drag]'), e = document.createElement('i'); e.id = 'woke-mark'; e.style.cssText = 'position:absolute;inset:0;background:#f0f;z-index:9999'; bar.append(e); const r = e.getBoundingClientRect(), z = devicePixelRatio; return new Promise(done => setTimeout(() => done([r.x, r.y, r.width, r.height].map(v => Math.round(v * z))), 400)) })()`)
    try { return { says, has: markIn((await look(`${name}-marked`)).pic, says) } } finally { await p.js("document.getElementById('woke-mark')?.remove(); 0") }
  }
  const z = ctx.screen.dpi / 96
  const page = async () => await p.js('[innerWidth, innerHeight].map(v => Math.round(v * devicePixelRatio))') ?? []
  // The page counts in whole pixels of its own, `z` of the screen's each: 2048 at 150 % are 1365.3, and it says 1366.
  const fit = (is, want) => is.length === 2 && is.every((v, i) => Math.abs(v - want[i]) < z)
  const near = (a, b, by) => a.every((v, i) => Math.abs(v - b[i]) <= by)
  await p.must(LIB, nameOf(LIB))
  await p.moveTo(LIB, 260, 90)
  await p.act('move 5 5')
  await sleep(500)
  const bar = await p.box('[data-widget-drag]', LIB)
  const first = await look('first'), { w, h } = first.pic
  const [w2, h2] = [Math.round(w * 0.8), Math.round(h * 0.8)]
  if (bar[0] + bar[2] > w2 - 20 || bar[1] + bar[3] > h2 - 20) throw new NotReached(`the library at ${show(bar)} doesn't fit a game of ${w2} x ${h2}`)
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
    const now = await p.box('[data-widget-drag]', LIB), whole = nw === w && nh === h
    const want = whole ? bar : movedTo(bar, [w, h], [nw, nh], z)
    if (!finds.check(`${name}: the library shows ${whole ? 'where it was' : "at its share of the game, in today's size for it"}`, now && near(now, want, whole ? 0 : 2), `${show(now)}, not ${show(want)}; it was ${show(bar)} on ${w} x ${h}`)) return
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
      if (!finds.check(`${name}: the overlay opens`, await p.overlay(true) && await p.wait(() => p.shows(LIB), 4000))) continue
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
      if (!finds.check(`${name}: its key opens it again`, await p.overlay(true) && await p.wait(() => p.shows(LIB), 4000))) return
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
export const putBuilds = (user, game, repo) => { const to = folder(user, game); fs.mkdirSync(to, { recursive: true }); fs.cpSync(path.join(repo, 'testing/fixtures', BUILDS[game].from), to, { recursive: true }) }

const builds = ctx => ({ before: kept => putBuilds(path.join(kept, 'user'), ctx.game, ctx.repo) })
const drawn = o => async ctx => { const s = await open(o)(ctx); s.lines = (...said) => ctx.logged(s.kept, ctx.game, said); return s }
/** Nothing on PAGE-NEEDS.md counts, and what is left ends sooner than for a player. */
const ENDS = 20
const needed = part('page-only-when-needed', 300, "With nothing switched on that needs the tools' page, the app starts without it. It comes for a tool from All tools, for one opened by its key and for an item's key, with the press; it ends some time after the last one is shut, and not while something typed is in it.",
  "That it isn't started for a player: some of what it does by itself isn't native yet (PAGE-NEEDS.md). How long it stays there: 5 minutes, here 20 s.", async (p, finds, ctx, s) => {
    const there = async () => { try { return (await p.pages()).some(t => t.type === 'page' && t.url.includes('woke.invalid')) } catch { return false } }
    const line = words => s.log.some(l => l.includes(words)), told = [], first = nameOf('woke-regex-library')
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
    }, 'woke-regex-library')) return
    // Again, soon: no new page.
    await p.tidy()
    await sleep(5000)
    finds.check('soon after it is still there', await there())
    finds.check('and opens the next tool at once', await p.open('woke-megalo', nameOf('woke-megalo')) && !p.said('the page loads'))
    if (!await ends('the last tool was shut')) return

    await p.item(ITEMS[ctx.game].map)
    if (!await cold('a map checked by key', () => p.key('Alt+M'), 'woke-map-check')) return
    finds.check('with the mods of that map', await p.wait(async () => /resist|damage|monster|player/i.test(await text(p, 'woke-map-check')), 6000), (await text(p, 'woke-map-check')).slice(0, 200))
    if (!await ends('the map check')) return
    if (!await cold('search by its key', () => p.key('Ctrl+Space'), 'woke-search')) return
    // Something half written stays in the box of a tool that is shut.
    if (!await p.open('woke-regex-library', first)) throw new NotReached(`${first} didn't open after it`)
    await p.press('input[placeholder*="earch"], input[placeholder*="ilter"]', 'woke-regex-library')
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
  { name: 'page-only-when-needed', page: true, start: 60000, open: start(ctx => ({ run: 'tools', page: false, title: `Woke page ${ctx.game}`, saved: true, env: { WOKE_PAGE_DONE: 'all', WOKE_PAGE_ENDS: String(ENDS) }, change: c => all(c, ctx.game) })), parts: [needed] },
  { name: 'tool-windows', page: true, start: 90000, open: open(builds), parts: [others, regex, save, building, market, data] },
  { name: 'tool-windows-bare', page: true, start: 90000, open: open(ctx => ({ change: c => SETTINGS.bare(c, ctx.game) })), parts: [campaign] },
  { name: 'tool-windows-poe1', page: true, games: [1], start: 90000, open: open(() => ({})), parts: [eight] },
  { name: 'tool-windows-decks', page: true, games: [1], start: 90000, open: drawn(() => ({})), parts: [deck] },
  { name: 'tool-windows-over', page: true, start: 90000, open: open(() => ({})), parts: [over] },
  { name: 'tool-windows-sites', page: true, start: 90000, open: open(() => ({})), parts: [real] }
]
