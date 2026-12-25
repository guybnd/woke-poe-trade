// A made-up app for parts/last-gaps.mjs: a loot filter the game has an older version of, the log of the keys, and a
// window of Settings whose movements are a colour of their own.
// `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'

const { WOKE_NATIVE_KEPT: kept, WOKE_TEST_HOME: user } = process.env
const NAME = 'Loot filter (woke)', LINE = `Enter paste[/itemfilter ${NAME}] Enter Enter Up Up Esc`, LEVELS = ['Soft', 'Regular', 'Semi-strict', 'Strict']
const hit = ([x, y], b) => !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]

function filter ({ game, how, say, where, gets }) {
  const folder = path.join(user, 'Documents/My Games', game === 2 ? 'Path of Exile 2' : 'Path of Exile'), file = path.join(folder, `${NAME}.filter`), set = path.join(kept, 'loot', `poe${game}`, 'settings.json'), client = path.join(kept, `Client${game}.txt`)
  const ORB = ['Chaos Orb', 'Sanguar Thread'][game - 1]
  let level = 1, open = false, steps = false, card = false, step = 4, saved = 4, waits = how === 'always', hover = false, town = true, read = fs.statSync(client).size, a = {}
  const write = () => {
    fs.mkdirSync(path.dirname(set), { recursive: true })
    fs.writeFileSync(file, `# WOKE-LOOT-FILTER-EDITOR\n# woke-poe-trade's own loot filter, ${LEVELS[level]}, with 0 changes.\n${step ? 'Show' : 'Hide'} # $type->woke->currency $tier->s${step}\n\tBaseType == "${ORB}"\n${'Show\n'.repeat(1100)}Show # $type->woke->rest $tier->unknown\n\tSetBackgroundColor 100 0 100 255\n`)
    fs.writeFileSync(set, JSON.stringify({ savedLevel: level }))
    saved = step
  }
  const reload = () => { app.front = true; open = false; waits = how === 'stays' || how === 'always'; gets(LINE); if (how === 'twice') gets(LINE) }
  const save = () => { if (how === 'dead') return; write(); if (how === 'untold') { app.front = true; card = false } else reload(); card = false }
  function draw () {
    const dock = {}, w = {}
    a = {}
    if (waits) { dock['icon loot-filter'] = [40, 1000, 40, 40]; if (hover) { dock['card loot-filter'] = [40, 850, 300, 140]; if (how !== 'no-reload') a.reload = [60, 900, 80, 20] } }
    if (open) { Object.assign(a, { 'loot-filter': [100, 40, 600, 400], ladder: [120, 100, 200, 20], close: [670, 48, 20, 20], save: [400, 340, 60, 20] }); if (steps) Object.assign(a, { 'new-file': [300, 140, 300, 150], done: [500, 260, 60, 20] }) }
    if (card) {
      w[`card: ${ORB}`] = [300, 300, 90, 20]; w['card says: Shows'] = [300, 330, 90, 20]; w[`card keys: ${step ? 'Big' : 'Hide'}`] = [300, 340, 90, 20]
      if ((step !== saved && how !== 'no-warning') || how === 'warns-always') a['banner-save'] = [500, 280, 40, 16]
    }
    where(dock, {}, 'dock'); where(a, w)
  }
  const app = {
    overlay: true, front: true,
    heard (what, rest) {
      const at = rest.split(' ').map(Number)
      if (what === 'move') hover = hit(at, [40, 1000, 40, 40]) || (hover && hit(at, [40, 850, 300, 190]))
      if (what === 'click') {
        if (hit(at, a['banner-save'])) save()
        else if (hit(at, a.reload)) reload()
        else if (steps) { if (hit(at, a.done)) { steps = false; reload() } } else if (hit(at, a.close)) open = false
        else if (hit(at, a.save)) { write(); steps = true }
      }
      if (what === 'key') {
        if (rest === 'Alt+Shift+F') { open = true; app.front = false }
        if (rest === 'Alt+F') { gets('Ctrl+C'); card = true; app.front = false }
        if (rest === 'Escape') { card = false; app.front = true }
        if (rest === 'Shift+Space') app.front = !app.front
        if (rest === '0' && card) { step = 0; if (how === 'saves-itself') write() }
        if (rest === 'Alt+]') { level++; write(); if (town || how === 'in-map') reload(); else waits = true }
      }
      draw()
    }
  }
  setInterval(() => { const t = fs.readFileSync(client, 'utf8').slice(read); if (!t) return; read += t.length; town = /town/i.test(t); draw() }, 50)
  say(`filters where ${folder}`)
  setTimeout(draw, 20)
  return app
}

function log ({ how, where }) {
  const file = path.join(kept, 'native-log.txt'), config = JSON.parse(fs.readFileSync(path.join(kept, 'apt-data/config.json'), 'utf8')), TOOL = `tool-${config.widgets.find(x => x.wmType === 'settings').wmId}`
  let lines = ['12:00 started'], open = false, page = false, on = false, other = false, got = '', a = {}
  const put = (l, disk) => { lines.push(l); if (disk) fs.appendFileSync(file, `${l}\n`) }
  fs.writeFileSync(file, '')
  function draw () {
    const w = {}
    a = {}
    if (!app.front && !other) {
      a[TOOL] = [1200, 10, 40, 40]
      if (open) {
        Object.assign(a, { settings: [0, 0, 800, 600], close: [770, 5, 25, 25], list: [0, 50, 200, 500], main: [200, 50, 600, 500] })
        w.Troubleshooting = [10, 100, 100, 20]
        if (page) {
          w['page Troubleshooting'] = [210, 60, 200, 20]
          Object.assign(a, { 'row Record all key presses': [210, 100, 580, 30], switch: [700, 105, 40, 20], 'row Log': [210, 150, 580, 300] })
          w[`= ${on ? 'On' : 'Off'}`] = [600, 105, 40, 16]
          w[`text ${lines.join('\n')}`] = [220, 160, 500, 280]
        }
      }
    }
    where(a, w)
  }
  const key = (name, letter) => {
    if (other) {
      got += ` ${name}`
      if ((!on && how !== 'hears-always') || how === 'deaf') return
      put(`outside the game: ${letter && how !== 'names-letters' ? 'a key' : `key ${name}`} down`, how === 'on-disk')
      if (how === 'bare-on-disk') fs.appendFileSync(file, `key ${name} down\n`)
    } else if (on) put(`${letter ? 'a key' : `key ${name}`} down`, true)
  }
  const app = {
    front: true, overlay: true,
    heard (what, rest) {
      let told
      const at = rest.split(' ').map(Number)
      if (what === 'key') { if (rest === 'Shift+Space') app.front = !app.front; else key(rest) }
      if (what === 'type') for (const c of rest) key(c.toUpperCase(), true)
      if (what === 'other') { other = true; told = 'true' }
      if (what === 'other-got') { told = got.trim(); got = '' }
      if (what === 'game') { other = false; app.front = true; told = 'true' }
      if (what === 'click') { if (hit(at, a[TOOL])) open = true; else if (hit(at, a.switch)) on = !on; else if (open && hit(at, [10, 100, 100, 20])) page = true }
      draw()
      return told
    }
  }
  setTimeout(draw, 20)
  return app
}

function moving ({ how, where, say }) {
  const file = path.join(kept, 'apt-data/config.json'), config = () => JSON.parse(fs.readFileSync(file, 'utf8')), TOOL = `tool-${config().widgets.find(x => x.wmType === 'settings').wmId}`
  const PAGES = ['Price check', 'Look & icon row', 'Hotkeys', 'Market & flips'], slower = Number(process.env.WOKE_SLOW_MOVES ?? 1)
  let open = false, page = PAGES[0], tab = 0, turn = 0, on = true, at = 0, over = 0, frames = 0, a = {}, w = {}, late = null
  const moves = (what, ms) => {
    frames += 5
    if (how === `${what}-jumps` || (!on && how !== `${what}-anyway`)) return
    over = how === `${what}-goes-on` ? Infinity : Date.now() + ms * slower
  }
  function draw () {
    a = {}; w = {}
    if (!app.front) {
      a[TOOL] = [600, 10, 30, 30]
      if (open) {
        Object.assign(a, { settings: [0, 0, 600, 360], close: [570, 5, 25, 25], list: [0, 50, 200, 300], main: [200, 50, 400, 300] })
        PAGES.forEach((n, i) => { w[n] = [10, 60 + 30 * i, 100, 20] })
        w[`page ${page}`] = [210, 60, 200, 20]
        if (page === PAGES[3]) { w['Drop weights'] = [210, 90, 100, 20]; Object.assign(a, { 'tab-Essences': [210, 120, 60, 20], 'tab-Scarabs': [280, 120, 60, 20] }) }
        if (page === PAGES[1]) { Object.assign(a, { 'row Animations': [210, 100, 380, 30], switch: [500, 105, 40, 20] }); w[`= ${on ? 'On' : 'Off'}`] = [400, 105, 40, 16] }
      }
    }
    where(a, w)
  }
  const app = {
    front: true, overlay: true,
    picture: () => (Date.now() < over ? [200, 0, (turn = 1 - turn) * 90] : [10, 40 + at / 3 % 200, 20 + 60 * PAGES.indexOf(page) + (open ? 9 : 0) + 20 * tab]),
    heard (what, rest) {
      const spot = rest.split(' ').map(Number), scroll = (what, by) => { if (page !== PAGES[0] || how === 'stuck') return; const was = at; at = Math.min(300, Math.max(0, at + by)); if (at !== was) moves(what, 200) }
      if (what === 'key' && rest === 'Shift+Space') app.front = !app.front
      if (what === 'key' && rest === 'PageDown') scroll('page-down', 150)
      if (what === 'wheel') scroll('wheel', -spot[0])
      if (what === 'click') {
        const to = PAGES.find((_, i) => hit(spot, [10, 60 + 30 * i, 100, 20]))
        if (!open && hit(spot, a[TOOL])) { open = true; moves('window', 120) } else if (open && hit(spot, a.close)) open = false
        else if (hit(spot, a['tab-Essences'])) { tab = 0; moves('tab', 150) } else if (hit(spot, a['tab-Scarabs'])) { tab = 1; moves('tab', 150) } else if (hit(spot, a.switch)) { on = !on; if (how !== 'unsaved') fs.writeFileSync(file, JSON.stringify({ ...config(), animations: on })) } else if (open && to) {
          const go = () => { page = to; at = 0; if (how === 'page-slides') moves('page', 150); draw() }
          // One that takes no click before it is there.
          if (how === 'deaf' && Date.now() < over) { clearTimeout(late); late = setTimeout(go, over - Date.now()) } else go()
        }
      }
      draw()
    }
  }
  if (process.env.WOKE_WAKES) {
    // A minute of its own takes no more than this.
    setInterval(() => {
      if (how === 'draws-on' && at) frames += 60
      if (how === 'draws-shut' && !open) frames += 3
      say(`wakes in 60 s: 16 ms, by cycles 4.0 (app 16/4.0); ${frames ? `frame drawn: overlay ${frames}` : 'nothing woke'}`)
      frames = 0
    }, 1500)
  }
  setTimeout(draw, 20)
  return app
}

/** A price check with two lines and Craft, on a display at 150 %. */
function mouse ({ how, where }) {
  let at = [5, 5], ctrl = false, open = '', held = false, stale = false, a = {}
  const L = 48, on = n => hit(at, a[n]), pictures = fs.readdirSync(path.join(kept, 'pictures'))
  if (!/^[0-9a-f]{16}-CurrencyRerollRare\.png$/.test(pictures[0])) throw new Error(`not the orb's picture: ${pictures}`)
  function draw () {
    a = {}
    if (open === 'check') Object.assign(a, { name: [100, 50, 400, 40], filters: [100, 100, 400, 200], close: [470, 60, 20, 20], 'row-3': [110, 110, 380, 40], 'min-3': [380, 115, 50, 30], 'row-4': [110, 160, 380, 30] })
    if (open === 'craft') { Object.assign(a, { 'woke-craft': [0, 0, 640, 360], 'orb-chaos': [10, 60, 30, 30], card: [100, 60, 200, 200] }); if (held) a.picked = [100, 270, 200, 40] }
    where(a)
  }
  function pointer () {
    if (!open) return 'windows arrow'
    if (held && !(how === 'orb-only-there' && on('card'))) return how === 'small-orb' ? 'an orb 48' : 'an orb 72'
    const line = on('row-3') || on('row-4')
    if (on('min-3') && how !== 'lens-on-numbers') return `across ${L}`
    if (how === 'lens-everywhere' && ctrl) return `a lens ${L}`
    if (line && (ctrl || how === 'lens-always') && how !== 'no-lens' && !stale) return `a lens ${L}`
    return line || on('close') || on('orb-chaos') ? `gold ${L}` : `dark ${L}`
  }
  const app = {
    front: true, overlay: true,
    heard (what, rest) {
      if (['move', 'click'].includes(what)) { at = rest.split(' ').map(Number); stale = false }
      if (what === 'down' || what === 'up') { ctrl = what === 'down'; stale = how === 'lens-late' && ctrl }
      if (what === 'click' && on('orb-chaos') && how !== 'no-orb') held = true
      if (what === 'key') {
        if (rest === 'Ctrl+D') { open = 'check'; app.front = false }
        if (rest === 'Alt+C') { open = 'craft'; app.front = false }
        if (rest === 'Shift+Space') { app.front = !app.front; if (app.front) open = '' }
        if (rest === 'Escape') { if (held) held = how === 'stays-in-hand'; else { open = ''; app.front = true } }
      }
      draw()
      return what === 'pointer' ? pointer() : undefined
    }
  }
  setTimeout(draw, 20)
  return app
}

export default tell => (process.env.WOKE_SLOW_MOVES || process.env.WOKE_WAKES ? moving : fs.existsSync(path.join(kept, 'pictures')) ? mouse : JSON.parse(fs.readFileSync(path.join(kept, 'apt-data/config.json'), 'utf8')).widgets.some(w => w.wmId === 90) ? filter : log)(tell)
