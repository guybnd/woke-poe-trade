// A made-up Market, Stacked decks, Flips and Disenchant for the parts of parts/market-windows.mjs:
// lists that sort and filter, boxes to type in, an item's menu, notes with an Undo, and the cards over the game. `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'

const kept = process.env.WOKE_NATIVE_KEPT, MARKET = 'woke-market-tracker', DECKS = 'woke-stacked-decks', FLIPS = 'woke-scarab-flip', DUST = 'woke-disenchant', SETTINGS = 'settings'
const NAMES = { market: MARKET, 'stacked decks': DECKS, flips: FLIPS, disenchant: DUST }
const inside = ([x, y], b) => !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]
const PRICES = { 1: [['Divine Orb', 180], ['Orb of Annulment', 6], ['Exalted Orb', 12], ['Ambush Scarab of Containment', 8], ['Rain of Chaos', 0.5]], 2: [['Divine Orb', 404], ['Orb of Alchemy', 5], ['Ancient Infuser', 300], ['Orb of Chance', 2], ['Core Destabiliser', 9]] }
const DEAR = { 1: ['The Doctor', 900], 2: ["Aldur's Legacy", 300000] }, UNIQUES = [["Kaom's Heart", 15], ['Kingmaker', 91], ['Mageblood', 36000], ['Headhunter', 9000]]
const CARDS = { 'The Doctor': 900, 'The Nurse': 60, 'Rain of Chaos': 0.5 }, FAMILIES = ['Scarabs', 'Essences', 'Tattoos', 'Catalysts']

export default ({ game, how, say, where, gets }) => {
  const client = path.join(kept, `Client${game}.txt`), file = path.join(kept, 'apt-data/config.json')
  const read = () => JSON.parse(fs.readFileSync(file, 'utf8')), c = read(), tool = t => c.widgets.find(w => w.wmType === t)
  const save = () => fs.writeFileSync(file, JSON.stringify(c))
  const list = () => (game === 2 ? tool(MARKET).poe2 : tool(MARKET))
  let from = fs.statSync(client).size, mouse = [5, 5], front = true, opened = null, picker = false, typed = '', card = null, home = false, menu = false, field = null, box = '', note = null, tab = 'Prices', sort = null, filter = '', find = '', editor = false, fold = false, big = 0
  const cards = () => { const s = tool(DECKS)?.session; return Object.entries(s?.cards ?? {}).map(([name]) => ({ name, worth: s.edits?.[name]?.each ?? CARDS[name], out: s.edits?.[name]?.out })).toSorted((a, b) => (how === 'unsorted' ? 1 : -1) * (a.worth - b.worth)) }
  const edit = (name, more) => { const s = tool(DECKS).session; (s.edits ??= {})[name] = { ...s.edits[name], ...more }; if (how !== 'unsaved') save() }
  const icons = () => [...(home && list()?.watchlist.some(w => w.alertState) && how !== 'no-icon' ? ['market'] : []), ...(game === 1 && tool(DECKS)?.session ? ['stacked-decks'] : [])]
  const icon = id => [900 + icons().indexOf(id) * 60, 1300, 40, 40]

  let areas = {}, dock = {}, words = []
  const put = (name, at, said = []) => { (areas[name] ??= []).push(at); said.forEach((w, i) => words.push([w, [at[0] + 40 + i * 200, at[1] + 2, 100, Math.max(4, at[3] - 4)]])) }
  const every = (name, b = null) => (areas[name] ?? []).filter(a => !b || inside([a[0] + a[2] / 2, a[1] + a[3] / 2], b))
  const on = (name, b) => every(name, b).some(a => inside(mouse, a))
  const X = 100, Y = 100, W = 700
  function shelf () {
    const l = PRICES[game].filter(r => how === 'no-filter' || r[0].toLowerCase().includes(filter.toLowerCase()))
    return sort === null || how === 'no-sort' ? l : l.toSorted((a, b) => (sort ? 1 : -1) * a[0].localeCompare(b[0], 'en'))
  }
  const alerts = w => ['above', 'below'].flatMap(s => (w[`${s}Div`] ? [`${s === 'above' ? '≥' : '≤'} ${(+w[`${s}Div`]).toLocaleString('en')}`] : []))
  function draw () {
    areas = {}; dock = {}; words = []
    for (const i of icons()) dock[`icon ${i}`] = icon(i)
    if (card) {
      const [x, y] = dock[`card ${card}`] = [860, 1000, 400, 290]
      if (card === 'market') list().watchlist.forEach((w, i) => put(`past-${w.name}`, [x, y + 20 + i * 24, 400, 22], [how === 'nameless' ? 'An item' : w.name]))
      else cards().forEach((r, i) => { const at = [x, y + 20 + i * 24, 400, 22]; put(`card-${r.name}`, at, [r.name]); if (field === r.name) put('price-box', [x + 330, at[1], 60, 20]); else { put(`price ${r.name}`, [x + 330, at[1], 60, 20]); words.push([String(r.worth), [x + 335, at[1] + 2, 40, 16]]) } })
    }
    if (front) return
    put('all-tools', [10, 200, 40, 40])
    if (picker) put('popup', [900, 200, 300, 300])
    if (!opened) return
    put(opened, [X, Y, W, 700]); put('close', [X + W - 26, Y + 4, 20, 20])
    if (note) put('note-undo', [X + 500, Y + 670, 60, 20])
    const row = (i, said) => { const at = [X, Y + 120 + i * 30, W, 28]; put(`row-${i}`, at, said); return at }
    if (opened === MARKET) {
      ['Prices', 'Map', 'Watchlist'].forEach((t, i) => put(`tab-${t}`, [X + 10 + i * 100, Y + 40, 90, 24]))
      if (tab === 'Prices') { put('filter', [X + 10, Y + 70, 300, 20]); put('sort-name', [X + 10, Y + 95, 60, 20]); shelf().forEach((r, i) => row(i, [r[0], ...(how === 'no-price' ? [] : [`${r[1]} c`])]))
        // The next is cut off at the list's end: only its price can be read.
        if (shelf().length > 2) put(`row-${shelf().length}`, [X, Y + 120 + shelf().length * 30, W, 9], ['1925 c'])
      }
      if (tab === 'Map') for (let i = 0; i < 6; i++) put(`tile-${i}`, [X + i * 100, Y + 100, 90, 90])
      if (tab === 'Watchlist') {
        list().watchlist.forEach((w, i) => { const at = row(i, [w.name, ...alerts(w)]); put('star', [X + 5, at[1] + 4, 20, 20]); put('alerts', [X + 450, at[1] + 4, 100, 20]) })
        if (editor) { put('editor', [X, Y + 150, W, 30]); put('above', [X + 50, Y + 155, 100, 20]); put('below', [X + 250, Y + 155, 100, 20]) }
      }
      // The tooltip of the line under the mouse, and its menu.
      const r = tab === 'Prices' && shelf()[Math.floor((mouse[1] - Y - 120) / 30)]
      if (r && inside(mouse, [X, Y + 120, W, 150]) && how !== 'no-tip') words.push([r[0], [mouse[0] + 20, 700, 200, 20]])
      if (menu) { put('item-menu', [X + 200, Y + 400, 300, 80]); put('Watch', [X + 210, Y + 420, 60, 40]) }
    }
    if (opened === DECKS) {
      const all = cards(), cheap = r => r.worth < 1
      const shown = [...all.filter(r => !cheap(r)), ...(fold ? all.filter(cheap) : [])]
      shown.forEach((r, i) => { const at = [X, Y + 120 + i * 30, W, 28]; put(`card-${r.name}`, at, [r.name]); if (field === r.name) put('price-box', [X + 600, at[1] + 4, 60, 20]); else { put('price', [X + 600, at[1] + 4, 60, 20]); words.push([String(r.worth), [X + 605, at[1] + 6, 40, 14]]) } put(r.out ? 'back' : 'leave', [X + 500, at[1] + 4, 20, 20]) })
      if (all.some(cheap)) put('cheap', [X, Y + 120 + shown.length * 30, W, 26])
    }
    if (opened === FLIPS) {
      const now = FAMILIES.indexOf(tool(FLIPS).family ?? 'Scarabs')
      FAMILIES.forEach((f, i) => put(`tab-${f}`, [X + 10 + i * 100, Y + 40, 90, 24], [f]))
      put('weights', [X + 580, Y + 670, 80, 20])
      if (how === 'skeleton' && now === 1) return
      if (now === 2) put('no-prices', [X, Y + 120, W, 60]); else for (let i = 0; i <= (how === 'one-list' ? 0 : now); i++) row(i, ['One', '5 c'])
    }
    if (opened === SETTINGS) {
      words.push([how === 'weights-away' ? 'Movers' : 'Drop weights', [X + 50, Y + 200, 200, 20]])
      words.push([tool(FLIPS).family.replace(/s$/, ''), [X + 50, Y + 260, 200, 20]])
    }
    if (opened === DUST) {
      put('box Unique or base', [X + 10, Y + 70, 200, 20])
      UNIQUES.filter(u => how === 'dust-all' || u[0].toLowerCase().includes(find.toLowerCase())).forEach((u, i) => { const at = row(i, [u[0], `${u[1]} c`]); put('bought', [X + 660, at[1] + 4, 20, 20]) })
      if (Object.keys(tool(DUST).bought ?? {}).length) put('clear-ticked', [X + 600, Y + 670, 90, 20])
    }
  }
  function tell () {
    draw()
    say(`overlay where ${JSON.stringify({ areas: Object.entries(areas).flatMap(([n, all]) => all.map(b => [n, b])), words })}`)
    where(dock, {}, 'dock')
  }

  const price = () => { if (box !== '') edit(field, { each: +box }) }
  function done (keep) {
    if (field === 'above' || field === 'below') { const w = list().watchlist.at(-1); if (keep || how === 'keeps') { w[`${field}Div`] = +box || null; if (how !== 'unsaved') save() } } else if (field in CARDS) { if (keep || how === 'keeps') price(); if (card) front = how !== 'holds' }
    field = null; box = ''
  }
  function click () {
    const w = every(opened ?? '')[0]
    if (menu) { if (on('Watch')) { if (how !== 'not-watched') list().watchlist.push({ type: 'Currency', name: menu, variant: '' }); save() } menu = false; return }
    if (on('all-tools')) { picker = true; typed = ''; return }
    if (card === 'stacked-decks') { const r = cards().find(r => on(`price ${r.name}`)); if (r) { field = r.name; box = ''; front = false; return } }
    if (front) return card ? undefined : gets('click')
    if (field && !on('filter')) done(true)
    if (on('close', w)) { opened = null; note = null; return }
    if (on('note-undo')) { if (how !== 'no-undo') note?.(); note = null; return save() }
    for (const t of ['Prices', 'Map', 'Watchlist']) if (on(`tab-${t}`)) tab = t
    if (on('sort-name')) sort = !sort
    for (const f of ['filter', 'above', 'below', 'box Unique or base']) if (on(f)) { field = f; box = '' }
    if (on('alerts')) editor = true
    if (on('star')) { const was = list().watchlist; list().watchlist = []; note = () => { list().watchlist = was }; save() }
    const r = opened === DECKS && cards().find(r => on(`card-${r.name}`))
    if (r && on('price')) { field = r.name; box = '' }
    if (r && on('leave')) { edit(r.name, { out: true }); note = () => edit(r.name, { out: undefined }) }
    if (on('cheap')) fold = !fold
    for (const f of FAMILIES) if (on(`tab-${f}`)) { tool(FLIPS).family = f; if (how !== 'unsaved') save() }
    if (on('weights') && how !== 'no-weights') { opened = SETTINGS; return }
    if (on('bought')) { const i = Math.floor((mouse[1] - Y - 120) / 30); tool(DUST).bought = { [UNIQUES[i][0]]: 1 }; if (how !== 'unsaved') save() }
    if (on('clear-ticked')) { const was = tool(DUST).bought; tool(DUST).bought = {}; note = () => { tool(DUST).bought = was }; save() }
  }
  const app = {
    get front () { return front },
    set front (to) { front = to; menu = false; card = null; picker = false; setImmediate(tell) },
    heard (what, rest) {
      if (['move', 'click', 'right'].includes(what)) {
        mouse = rest.split(' ').map(Number)
        const id = icons().find(i => inside(mouse, icon(i)))
        if (id) card = id; else if (card && !field && !inside(mouse, [860, 1000, 400, 290])) card = null
        draw()
      }
      if (what === 'click') click()
      if (what === 'right' && opened === MARKET && tab === 'Prices') menu = shelf()[Math.floor((mouse[1] - Y - 120) / 30)]?.[0] ?? false
      if (what === 'type') { if (picker) typed += rest; else if (field) box += rest; if (field === 'filter') filter = box; if (field === 'box Unique or base') find = box }
      if (what === 'key') {
        if (rest === 'Enter' && picker) { picker = false; opened = NAMES[typed] } else if (rest === 'Enter' || rest === 'Escape') done(rest === 'Enter')
        else if (rest === 'Ctrl+A') { box = ''; if (field === 'filter') filter = '' }
      }
      setImmediate(tell)
      if (what === 'sound') { const since = Date.now() - big; return String(since < 600 && how !== 'silent' || how === 'twice' && since > 2500 && since < 3200 ? 300 : 0) }
    },
    picture: () => (Date.now() < big + 5000 && how !== 'no-popup' || how === 'stays' && big ? [200, 160, 60] : [10, 10, 10])
  }
  setTimeout(() => {
    // The prices came: they are saved, and held against the alerts.
    if (how !== 'not-recorded') {
      const at = path.join(kept, `woke-market${game === 2 ? '-poe2' : ''}`, 'Standard/snapshots')
      fs.mkdirSync(at, { recursive: true })
      fs.writeFileSync(path.join(at, `${Date.now()}.json`), JSON.stringify({ items: [{ name: DEAR[game][0], chaos: DEAR[game][1] }] }))
    }
    if (how === 'forgets') { list().watchlist = []; if (game === 1) { tool(DECKS).session = null; tool(DUST).bought = {} } }
    const w = list()?.watchlist.find(w => w.name === DEAR[game][0])
    if (w && how !== 'no-alert') { w.alertState = 'above'; save() }
    tell()
  }, 50)
  setInterval(() => {
    const now = fs.readFileSync(client, 'utf8'), said = now.slice(from)
    from = now.length
    for (const l of said.split('\r\n')) {
      const n = /<divination>\{(.+?)\}/.exec(l)?.[1]
      if (n) { const t = tool(DECKS); t.session ??= { cards: {} }; t.session.cards[n] = 1; save(); if (n === 'The Doctor' || how === 'cheap-too') big = Date.now() }
      if (/hideout/i.test(l)) home = true
    }
    if (said) tell()
  }, 40)
  return app
}
