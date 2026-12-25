// A made-up Trades and Trade searches for the parts of parts/trade-windows.mjs: offers from the game's log on a
// card and in a window, the sales log, an item's menu, and the saved searches with this PC's page beside them,
// which it asks as a browser would. `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'
import { debugPort } from './debug-port.mjs'

const kept = process.env.WOKE_NATIVE_KEPT, STEPS = ['Invite', 'Trade', 'Thanks']
const inside = ([x, y], b) => !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]

export default ({ game, how, say, where, gets }) => {
  const client = path.join(kept, `Client${game}.txt`), own = path.join(kept, 'trades.json'), unit = game === 1 ? 'c' : 'ex', price = `5 ${unit}`
  const tool = JSON.parse(fs.readFileSync(path.join(kept, 'apt-data/config.json'), 'utf8')).widgets.find(w => w.wmType === 'woke-trade-searches')
  let list = [...(game === 2 ? tool.poe2 : tool).entries, ...(how === 'both-games' ? (game === 2 ? tool : tool.poe2).entries : [])]
  // What a player's restart finds: the trades and the history, but no place of a window.
  const was = fs.existsSync(own) ? JSON.parse(fs.readFileSync(own, 'utf8')) : { sales: [], older: [], fold: false }
  let { sales, older, fold } = how === 'forgets' ? { sales: [], older: [], fold: false } : was
  let offers = [], read = fs.statSync(client).size, mouse = [5, 5], front = true, card = null, menu = null, note = null, tab = 'Offers', opened = null, up = null, typed = '', search = '', picker = false, field = null, clip = ''
  let site = null, by = [0, 0, 0, 0], first = null, over = false, seen = 0, fresh = 0, total = null, latest = '', loud = 0, open = 0
  const keep = () => fs.writeFileSync(own, JSON.stringify({ sales, older, fold }))
  let origin = null
  // The browser for the page beside: it goes some time after its last use, the overlay open or not.
  let browser = false, used = 0, ups = 0
  const ENDS = (+process.env.WOKE_PAGE_ENDS || 300) * 1000
  setInterval(() => {
    if (!browser || site && how !== 'ends-under-it' || how === 'overlay-holds' && !front || how === 'never-ends' || Date.now() - used < ENDS * (how === 'too-soon' ? 0.6 : 1)) return
    browser = false; site = null; noPages()
    if (how === 'to-the-game') app.front = true
    say('tools: nothing needs the page any more, it ends')
    if (how === 'not-again') origin = 'gone'
    tell()
  }, 100)
  const ask = async q => (origin ? fetch(origin + q).catch(() => {}) : undefined)
  const start = () => offers.find(o => !o.closed)

  let areas = {}, dock = {}, words = []
  const put = (name, box, said = []) => { (areas[name] ??= []).push(box); for (const w of said) words.push([w, box]) }
  const every = (name, box = null) => (areas[name] ?? []).filter(b => !box || inside([b[0] + b[2] / 2, b[1] + b[3] / 2], box))
  const on = (name, box) => every(name, box).some(b => inside(mouse, b))
  const icons = () => [...(offers.length ? ['trade'] : []), ...(site?.live ? ['trade-live'] : [])]
  const icon = id => [900 + icons().indexOf(id) * 60, 1300, 40, 40], cards = { trade: [860, 800, 400, 490], 'trade-live': [860, 1000, 400, 290] }
  function rows (all, x, y, w) {
    for (const o of all) {
      const at = [x, y, w, o === start() ? 70 : 24]
      put(`offer-${o.who}`, at)
      put('item', [x + 120, y + 2, 100, 20], [how === 'no-name' ? 'An item' : 'Tabula Rasa'])
      words.push([o.who, [x + 10, y + 2, 100, 20]], [price, [x + 300, y + 2, 40, 20]])
      if (o.here) put('is in your hideout', [x + 80, y + 2, 20, 20])
      if (o === start()) {
        STEPS.forEach((n, i) => { put(`${i < o.step ? 'done' : i === o.step ? 'now' : 'later'} ${n}`, [x + 10 + i * 70, y + 30, 60, 20]); put(n, [x + 10 + i * 70, y + 30, 60, 20]) })
        put('dismiss', [x + w - 30, y + 30, 22, 22])
      }
      y += at[3]
    }
    return y
  }
  function draw () {
    areas = {}; dock = {}; words = []
    for (const i of icons()) dock[`icon ${i}`] = icon(i)
    if (card) {
      const [x, y] = dock[`card ${card}`] = cards[card]
      if (card === 'trade') rows(offers, x, y + 10, 400); else {
        put(fresh ? 'new-results' : 'seen', [x + 10, y + 10, 30, 20])
        if (latest) put('result-0', [x + 40, y + 40, 200, 20], [latest])
      }
    }
    if (!front) {
      put('all-tools', [10, 200, 40, 40])
      if (picker) put('popup', [100, 200, 300, 300])
    }
    if (!front && opened === 'trades') {
      const x = 1400, y = 100, W = [x, y, 416, 500]
      put('woke-trade', W); put('close', [x + 390, y + 4, 20, 20]); put('tab-Offers', [x + 10, y + 40, 80, 24]); put('tab-Log', [x + 100, y + 40, 80, 24])
      if (tab === 'Offers') {
        let to = rows(offers, x, y + 80, 416)
        if (older.length) { put('history', [x, to, 416, 24]); if (fold) rows(older, x, to + 24, 416) }
      } else {
        const n = sales.length, sum = n ? `${n * 5} ${unit}` : `0 ${unit}`
        for (const [i, [name, v]] of [['Today', n ? `+${sum}` : sum], ['League net', n ? `+${sum}` : sum], ['Sold', how === 'sums' ? `9 ${unit}` : sum], ['Spent', `0 ${unit}`]].entries()) put(name, [x + i * 100, y + 80, 90, 30], [v])
        if (!n) put('no-sales', [x, y + 130, 416, 40])
        sales.forEach((who, i) => { const at = [x, y + 130 + i * 24, 416, 24]; put(`sale-${i}`, at); words.push(['Tabula Rasa', [x + 60, at[1], 100, 24]], [who, [x + 200, at[1], 100, 24]], [how === 'no-price' ? 'no price' : `+${price}`, [x + 340, at[1], 50, 24]]) })
      }
      if (note) put('note-undo', [x + 300, y + 460, 60, 24])
    }
    if (!front && opened === 'searches') {
      const x = 20 + by[0], y = 100 + by[1], W = [x, y, site ? 1500 + by[2] : 608, 500 + (site ? by[3] : 0)]
      put('woke-trade-searches', W); put('title', [x, y, W[2], 26]); put('close', [x + W[2] - 26, y + 4, 20, 20]); put('filter', [x + 10, y + 40, 580, 24])
      list.filter(e => `${e.name} ${e.url}`.toLowerCase().includes(search.toLowerCase())).forEach((e, i) => put(`saved-${e.id}`, [x + 190, y + 80 + i * 26, 400, 26], [e.name]))
      // As in the app: below a window as short as this one.
      if (over) put('note', [x + 150, y + W[3] + 6, 300, 30], ['The live search stopped. Open it again from the list.'])
      if (site && broken && how !== 'says-no-more') put('site-again', [x + 900, y + 200, 90, 26])
      if (site) { put('beside', [x + 610, y + 30, 880 + by[2], 460 + by[3]]); put('site-close', [x + 1460 + by[2], y + 32, 20, 20]); first ??= every('beside')[0] }
    }
    if (menu) {
      if (menu.of === 'live') { dock['menu trade-live'] = [860, 1100, 200, 60]; words.push(['Stop live search', [860, 1100, 200, 26]]) } else {
        const at = [menu.x, menu.y, 300, 100]
        put('menu', at)
        if (menu.of === 'item') ['Price', 'Trade', 'Wiki', 'Copy'].forEach((n, i) => put(n, [menu.x + i * 70, menu.y + 30, 60, 30])); else words.push(['Remove from the log', [menu.x, menu.y + 10, 200, 24]])
      }
    }
  }
  function tell () {
    draw()
    say(`overlay where ${JSON.stringify({ areas: Object.entries(areas).flatMap(([n, all]) => all.map(b => [n, b])), words })}`)
    where(dock, {}, 'dock')
  }

  /** What the browser's debug port lists. */
  let port = null, pages = [], breaks = 0, broken = false
  const debug = async urls => {
    pages = urls
    port ??= await debugPort(+/port=(\d+)/.exec(process.env.WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS)[1], () => pages, method => { if (method === 'Page.crash') setTimeout(crash, 50) })
  }
  const noPages = () => { port?.shut(); port = null }
  function crash () {
    const again = ++breaks <= 2 && how !== 'stays-broken' || how === 'hammers'
    say(`tools: a site's page ended by itself, ${again ? 'and loads again' : 'again and again: it is closed'}`)
    if (again) return ask('/said?up')
    broken = true
    pages = ['about:blank']
    tell()
  }
  async function visit (e) {
    const url = new URL(e.url)
    // No browser for it in a start with saved answers.
    if (url.host === 'www.pathofexile.com') { if (how !== 'says-nothing') over = true; if (how === 'drops') list = list.filter(x => x !== e); return tell() }
    over = false
    if (origin === 'gone') return tell()
    browser = true; used = Date.now()
    origin = url.origin
    if (!site && how !== 'whole-page') say("tools: a window for sites opens, without today's page")
    const alone = process.env.WOKE_TRADE_SITE === url.origin && how !== 'no-login'
    if (!site && alone) say('the trade site in a tool: its browser is up after 300 ms, 60 of them for the engine')
    if (!port && (!alone || how === 'two-browsers')) say('tools: its browser is up after 300 ms, 60 of them for the engine')
    await debug([e.url, ...(how === 'two-browsers' || how === 'empty-page' ? ['about:blank'] : [])])
    site = { live: /\/live(\?|$)/.test(e.url) }
    total = null
    const page = await fetch(url).then(a => a.text())
    await ask(page.includes('Woke test site') ? '/said?up' : '/said?what=up')
    if (site.live) { site.asks = setInterval(async () => { const n = await (await ask('/new'))?.json?.() ?? []; if (!site && how !== 'goes-on') return; if (n.length) { fresh += n.length; latest = n[0].name; if (how !== 'silent') loud = Date.now() + 500; tell() } }, 300) }
  }
  // An empty page keeps the browser for the next one.
  const leave = () => { if (how === 'browser-goes') noPages(); else pages = ['about:blank']; if (how !== 'goes-on') clearInterval(site?.asks); if (site) used = Date.now(); site = null; field = null }
  function send (o, i) {
    const line = [`/invite ${o.who}`, `/tradewith ${o.who}`, `@${o.who} Thanks, have fun!`][i]
    for (let n = how === 'twice' ? 2 : 1; n--;) gets(`paste[${line}]`)
    o.step = Math.max(o.step, i + 1)
    if (o.step === 3) { o.closed = true; if (how !== 'not-logged') sales.push(o.who); keep() }
  }
  function click () {
    const w = opened === 'trades' ? every('woke-trade')[0] : every('woke-trade-searches')[0]
    if (menu) {
      if (menu.of === 'live') { if (inside(mouse, [860, 1100, 200, 26])) leave() } else if (menu.of === 'sale') { sales = []; note = 'sale'; keep() } else if (on('Copy', every('menu')[0])) { if (how !== 'no-copy') clip = 'Tabula Rasa'; if (how === 'menu-leaks') gets('click') }
      menu = null
      return
    }
    if (on('all-tools')) { picker = true; typed = ''; return }
    if (card === 'trade' || opened === 'trades') {
      const o = start(), i = STEPS.findIndex(n => every(`offer-${o?.who}`).some(b => on(n, b)))
      if (o && i >= 0) return send(o, i)
      if (o && on('dismiss')) { o.closed = o.dismissed = true; note = o.who; setTimeout(() => { if (!o.closed) return; offers = offers.filter(x => !x.closed); if (!older.some(x => x.who === o.who)) older.push(o); keep(); tell() }, 400); return }
      if (on('note-undo', w)) { if (note === 'sale') sales = ['Window_buyer']; else { const x = offers.find(x => x.who === note); if (x && how !== 'no-undo') x.closed = x.dismissed = false } note = null; return keep() }
      if (on('tab-Log')) tab = 'Log'
      if (on('tab-Offers')) tab = 'Offers'
      if (on('history')) { fold = !fold; keep() }
    }
    if (opened === 'searches') {
      if (on('site-close', w)) return leave()
      if (on('site-again', w)) { if (how !== 'dead-button') { broken = false; pages = [origin + '/']; ask('/said?up') } return }
      const e = list.find(e => on(`saved-${e.id}`))
      if (e) { visit(e); return }
      if (on('filter')) field = 'filter'
      else if (on('beside')) { if (!broken && how !== 'unseen-page' && !(how === 'under' && ups > 2) && !(how === 'too-small' && mouse[0] > first[0] + 600) && !(how === 'left-behind' && !inside(mouse, first))) { field = 'page'; ask('/said?click') } }
    }
    if (on('close', w)) { opened = null; note = null; return }
    if (front && !card) { if (how === 'in-the-way' && site) ask('/said?click'); else gets('click') }
  }
  const app = {
    get front () { return front },
    set front (to) { if (front && !to && site) ups++; front = to; if (how === 'overlay-is-use') used = Date.now(); menu = null; card = null; picker = false; setImmediate(tell) },
    heard (what, rest) {
      const n = rest.split(' ').map(Number)
      let told
      if (['move', 'click', 'right'].includes(what)) {
        mouse = n.slice(0, 2)
        const id = icons().find(i => inside(mouse, icon(i)))
        if (id && !menu) card = id; else if (card && !menu && !inside(mouse, cards[card])) { if (card === 'trade-live' && how !== 'unseen') fresh = 0; card = null }
        draw()
      }
      if (what === 'click') click()
      if (what === 'drag' && opened === 'searches') {
        const W = every('woke-trade-searches')[0], [dx, dy] = [n[2] - n[0], n[3] - n[1]]
        mouse = n.slice(2)
        if (inside(n, [W[0] + W[2] - 14, W[1] + W[3] - 14, 14, 14])) { by[2] += dx; by[3] += dy } else if (inside(n, every('title')[0])) { by[0] += dx; by[1] += dy }
      }
      if (what === 'right') {
        if (inside(mouse, icons().includes('trade-live') && icon('trade-live'))) menu = { of: 'live' }
        else if (card && on('item')) menu = { of: 'item', x: mouse[0], y: mouse[1] }
        else if (opened === 'trades' && every('sale-0').some(b => inside(mouse, b))) menu = { of: 'sale', x: mouse[0], y: mouse[1] }
      }
      if (what === 'type') {
        if (picker) typed += rest
        else if (field === 'filter' && !front) { search += rest; if (how === 'both-hear') for (const c of rest) ask(`/said?key%20Key${c.toUpperCase()}`) } else if (field === 'page') { if (how === 'list-hears') search += rest; else for (const c of rest) ask(`/said?key%20Key${c.toUpperCase()}`) }
      }
      if (what === 'key') {
        if (rest === 'Enter' && picker) { picker = false; opened = typed === 'trades' ? 'trades' : 'searches'; open++ } else if (rest === 'Delete') search = ''
        else if (rest === 'Escape' && field === 'page' && how !== 'stuck') { field = null; app.front = true } else if (rest === 'Escape' && !front && !field && !opened) { app.front = true; if (how === 'escape-leaks') gets('Escape') } else if (rest === 'Ctrl+W' && field === 'page' && how !== 'stays') { leave(); opened = null } else if (rest === 'K' && front && how !== 'eats-keys') gets('K')
      }
      if (what === 'clip') { if (rest) { clip = rest; told = 'true' } else told = clip }
      if (what === 'sound') { told = String(Date.now() < loud || how === 'noisy' ? 300 : 0) }
      setImmediate(tell)
      return told
    },
    picture: () => [10, 10, 10]
  }
  say(how === 'needs-it' ? 'tools: the page is needed with no tool open: sessions' : 'tools: nothing needs the page with no tool open')
  setTimeout(tell, 50)
  setInterval(() => {
    const now = fs.readFileSync(client, 'utf8'), said = now.slice(read)
    read = now.length
    for (const l of said.split('\r\n')) {
      const who = /@From (\w+):/.exec(l)?.[1], came = /: (\w+) has joined the area/.exec(l)?.[1]
      if (who && !(how === 'loses' && !opened && offers.length)) offers.push({ who, step: 0 })
      if (came) for (const o of offers) if (o.who === came) o.here = true
      if (/Trade accepted/.test(l)) { const o = start(); if (o) o.step = 2 }
    }
    if (said) tell()
  }, 40)
  return app
}
