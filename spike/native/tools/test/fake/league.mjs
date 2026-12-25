// A made-up app for parts/league.mjs: a price check, the League row of Settings, a filter's file and its icon.
// Its prices are those the part put in the saved answers. `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'

const { WOKE_NATIVE_KEPT: kept, WOKE_SAVED_WEB: web, WOKE_TEST_HOME: home } = process.env
const json = f => { try { return JSON.parse(fs.readFileSync(f, 'utf8')) } catch { return null } }
const inside = ([x, y], b) => !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]
const LISTED = { 1: ['Standard', 'Testleague', 'Hardcore Testleague'], 2: ['Standard', 'Forbidden Rites', 'HC Forbidden Rites'] }

export default ({ game, how, say, where }) => {
  const CONFIG = path.join(kept, 'apt-data/config.json'), client = path.join(kept, `Client${game}.txt`), loot = path.join(kept, 'loot', `poe${game}`, 'settings.json')
  const folder = path.join(home, 'Documents/My Games', game === 2 ? 'Path of Exile 2' : 'Path of Exile'), filter = path.join(folder, 'Loot filter (woke).filter')
  const saved = () => { const c = json(CONFIG); return game === 2 ? c.woke.poe2.leagueId : c.leagueId }
  const again = fs.existsSync(loot), first = LISTED[game][1]
  let league = again && how === 'forgets' ? first : saved(), text = '', up = null, title = null, one = null, menu = false, page = false, open = false, typing = null, words = '', card = false, map = false, told = league, read = fs.statSync(client).size, mouse = [5, 5], places = {}, n = 0
  const own = l => path.join(web, 'leagues', encodeURIComponent(l))
  /** A divine in chaos. None: poe.ninja has no such league. */
  const divine = l => {
    if (/\(PL/.test(l)) return null
    const at = fs.existsSync(own(l)) ? own(l) : web
    return (game === 1 ? json(path.join(at, 'native/overviews.json'))?.currencyOverviews.flatMap(o => o.lines).find(x => x.name === 'Divine Orb').chaos : json(path.join(at, 'poe2-ninja/Currency.json'))?.core.rates.chaos) ?? null
  }
  const write = () => {
    fs.mkdirSync(folder, { recursive: true }); fs.mkdirSync(path.dirname(loot), { recursive: true })
    fs.writeFileSync(filter, `# WOKE-LOOT-FILTER-EDITOR\n# ${league}\n${'Show\n'.repeat(1100)}Show # $type->woke->rest $tier->unknown\n\tSetBackgroundColor 100 0 100 255\n`)
    fs.writeFileSync(loot, JSON.stringify({ savedLevel: 1, savedPricesLeague: league }))
  }
  const asks = l => { if (!/\(PL/.test(l)) say(`asked: poe.ninja/poe${game}/api/economy/overview?league=${encodeURIComponent(l)}&type=Currency`) }
  const url = l => `/${game === 2 ? 'trade2' : 'trade'}/search/${game === 2 ? 'poe2/' : ''}${l}`
  function follow (to) {
    if (how === 'deaf') return
    const was = league
    league = to
    say(`league: ${to}`)
    if (one && how !== 'old-last') title = to
    if (one && how === 'new-check') one = { league: to, tick: false, min: '', listed: false }
    if (one && how === 'no-listings') one.listed = false
    if (one && how === 'no-number') one.min = ''
    if (one && how === 'other-league') one.league = to
    if (one && how === 'searches-itself') ask(one)
    asks(how === 'old-prices' ? was : to)
    if ((divine(to) !== null && how !== 'old-filter') || how === 'overwrites') setTimeout(write, 100)
    if (!(how === 'one-private' && /\(PL/.test(was))) told = to
  }
  function ask (c) { say(`asked: www.pathofexile.com/api${url(how === 'old-search' ? first : c.league)} {}`); c.listed = true }
  function pick (to) {
    if (how !== 'not-saved') { const c = json(CONFIG); if (game === 2) c.woke.poe2.leagueId = to; else c.leagueId = to; fs.writeFileSync(CONFIG, JSON.stringify(c)) }
    follow(to)
  }
  function tell () {
    const a = {}, w = {}, dock = {}, over = !app.front
    if (up === 'card') { a['instant-price'] = [900, 50, 200, 60]; const d = divine(how === 'old-prices' ? first : league); w[d ? `price ${d}` : 'no price'] = [910, 60, 100, 20] }
    if (up === 'window') {
      Object.assign(a, { name: [900, 50, 200, 20], filters: [900, 80, 200, 200], trade: [900, 300, 50, 20], search: [960, 300, 50, 20] })
      w[`league ${title}`] = [900, 20, 200, 20]
      a['row-7'] = [900, 90, 200, 20]
      w['Adds fire'] = [960, 92, 100, 16]
      if (one.tick) { a['min-7'] = [905, 91, 40, 18]; if (one.min) w[one.min] = [910, 93, 20, 14] } else a['words-7'] = [960, 92, 100, 16]
      if (one.listed) {
        a['listing-0'] = [900, 340, 200, 20]
        a.count = [900, 300, 150, 20]
        w['20 of 80 found'] = [980, 303, 60, 10]
        a.who = [900, 322, 200, 16]
        w[one.league === title || how === 'silent' ? 'Online' : `Online, ${one.league}`] = [905, 324, 150, 12]
        if (menu) { a['online-menu'] = [1100, 322, 300, 200]; LISTED[game].forEach((l, i) => { w[l] = [1110, 330 + i * 30, 120, 20] }) }
      }
    }
    if (over && !up) {
      a[`tool-${json(CONFIG).widgets.find(x => x.wmType === 'settings').wmId}`] = [1200, 10, 40, 40]
      if (open) {
        Object.assign(a, { settings: [0, 0, 800, 600], close: [770, 5, 25, 25], list: [0, 50, 200, 500], main: [200, 50, 600, 500] })
        w['Game & league'] = [10, 100, 100, 20]
        if (page) {
          w['page Game & league'] = [210, 60, 200, 20]
          a['row League'] = [210, 100, 580, 80]
          for (const [i, l] of [...LISTED[game], LISTED[game].includes(saved()) ? 'Private' : saved()].entries()) w[l] = [220 + i * 130, 105, 120, 20]
          if (typing !== null) a['box My League (PL12345)'] = [220, 140, 200, 20]
        }
      }
    }
    if (map) dock['icon loot-filter'] = [900, 900, 40, 40]
    if (map && card) {
      dock['card loot-filter'] = [900, 700, 300, 190]
      const of = json(loot).savedPricesLeague
      if (of !== told && how !== 'quiet-icon') { w[`Your filter's prices are for ${of}, and the app is on ${told} now.`] = [910, 710, 280, 40]; a.rebuild = [910, 760, 80, 20] }
    }
    places = { ...a, ...Object.fromEntries(Object.entries(w).map(([k, v]) => [`w ${k}`, v])) }
    where(dock, {}, 'dock'); where(a, w)
  }
  const on = name => inside(mouse, places[name])
  // A pinned check gets the mouse once it has rested there a quarter of a second; until then a click is the game's.
  const CHECK = [890, 0, 700, 700]
  let pinned = false, came = null
  function rests () { came = inside(mouse, CHECK) ? came ?? Date.now() : null }
  function click () {
    if (up === 'window' && pinned && (came === null || Date.now() - came < 250)) return
    typed = on('min-7')
    if (menu && inside(mouse, places['online-menu'])) { const l = LISTED[game].find(l => on(`w ${l}`)); if (l && how !== 'menu-deaf') { one.league = l; ask(one) } } else if (on('search')) ask(one)
    else if (on('words-7')) one.tick = true
    else if (on('trade')) say(`not opened, this start calls no real site: https://www.pathofexile.com${url(how === 'old-link' ? first : encodeURIComponent(one.league))}/s${n++}`)
    else if (Object.keys(places).some(k => k.startsWith('tool-') && on(k))) open = true
    else if (on('w Game & league')) page = true
    else if (on('box My League (PL12345)')) words = ''
    else if (on('row League')) {
      const l = Object.keys(places).find(k => k.startsWith('w ') && !k.startsWith('w page') && on(k))?.slice(2)
      if (LISTED[game].includes(l)) pick(l); else if (l) typing = typing === null ? '' : null
    }
  }
  let front = true, typed = false
  const app = {
    get front () { return front },
    set front (on) { front = on; setImmediate(tell) },
    heard (what, rest) {
      if (what === 'item') text = fs.readFileSync(rest, 'utf8')
      if (what === 'type') { if (typed) one.min = rest; else words += rest }
      if (what === 'move' || what === 'click') { mouse = rest.split(' ').map(Number); card = inside(mouse, [900, 900, 40, 40]) || (card && inside(mouse, [900, 700, 300, 240])); menu = on('who') || (menu && inside(mouse, places['online-menu'])) }
      if (what === 'move' || what === 'click') rests()
      if (what === 'click') click()
      if (what === 'key') {
        if (rest === 'Ctrl+D') { pinned = false; up = /Divine Orb/.test(text) ? 'card' : 'window'; if (up === 'window') { title = league; one = { league, tick: false, min: '', listed: false } } say('check: copied 1 ms') }
        if (rest === 'Escape') up = null
        if (rest === 'Ctrl+P') { up = up ? null : 'window'; pinned = !!up }
        if (rest === 'Enter' && typing !== null && words) pick(words)
      }
      setImmediate(tell)
      return what === 'under' ? 'nothing' : undefined
    }
  }
  if (!again) write()
  say(`filters where ${folder}`)
  setTimeout(tell, 20)
  setInterval(() => { const now = fs.readFileSync(client, 'utf8'); if (now.length !== read) { read = now.length; map = true; tell() } }, 40)
  return app
}
