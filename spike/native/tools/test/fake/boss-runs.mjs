// A made-up Boss runs for the parts of parts/boss-runs.mjs: its window, icon and card. It goes by the game's log and
// writes the settings, as the real one does. `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'
import { BOSS, RUNS } from '../parts/boss-runs.mjs'

const kept = process.env.WOKE_NATIVE_KEPT
const inside = ([x, y], b) => !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]

export default ({ game, how, say, where, gets }) => {
  const client = path.join(kept, `Client${game}.txt`), file = path.join(kept, 'apt-data/config.json'), { id, drop, arena } = BOSS[game]
  const config = JSON.parse(fs.readFileSync(file, 'utf8')), tool = config.widgets.find(w => w.wmType === RUNS), own = game === 2 ? tool.poe2 : tool
  const all = ['Exalted', 'Chaos', 'Divines'].slice(game === 2 ? 0 : 1), UNIT = { Exalted: 'ex', Chaos: 'chaos', Divines: 'div' }
  if (how === 'loses-old' && own.kills[id].length === 1) own.kills[id] = []
  const save = () => fs.writeFileSync(file, JSON.stringify(config))
  let read = fs.statSync(client).size, area = '', front = true, mouse = [5, 5], hover = false, menu = false, window = false, tab = 'Drops', typing = null, text = '', typed = '', ticked = null, note = null, lines = null, /** Another boss than before is open. */ other = false, places = {}
  const on = name => inside(mouse, places[name])
  const here = () => area === arena[0] || (how === 'icon-stays' && area)
  const ICON = [900, 1300, 40, 40], CARD = [900, 900, 400, 390], W = [200, 100, 1000, 700]
  function draw () {
    const dock = {}, seen = {}, words = {}
    if (here()) dock['icon boss-runs'] = ICON
    if (here() && hover) {
      const [x, y] = dock['card boss-runs'] = CARD
      seen[`here-${how === 'wrong-boss' ? 'other' : id}`] = [x + 5, y + 5, 380, 300]; seen[`here-${drop}`] = [x + 10, y + 40, 200, 20]; seen.average = [x + 300, y + 330, 60, 20]
    }
    if (menu) { const [x, y] = dock['menu boss-runs'] = [900, 1100, 200, 180]; words['Log a kill'] = [x + 5, y + 5, 90, 24] }
    if (window) {
      const [x, y] = seen[RUNS] = W
      seen.close = [x + 960, y + 5, 22, 22]
      ;['Drops', 'My kills', 'Rates & sources'].forEach((t, i) => { seen[`tab-${t}`] = [x + 300 + i * 120, y + 120, 100, 24] })
      seen.entry = [x + 300, y + 80, 60, 24]; seen.loot = [x + 400, y + 80, 60, 24]; seen['run-time'] = [x + 600, y + 80, 60, 24]; seen['log-kill'] = [x + 800, y + 400, 150, 28]
      if (tab === 'Drops') {
        seen[other ? 'drop-Another' : `drop-${drop}`] = [x + 300, y + 160, 450, 30]; seen.chance = [x + 500, y + 162, 50, 26]
        if (typing === 'price') seen['price-box'] = [x + 600, y + 162, 60, 24]; else seen.cost = [x + 600, y + 162, 60, 24]
        if (on(`drop-${drop}`) || inside(mouse, seen[`drop-${drop}`])) seen.leave = [x + 440, y + 162, 20, 20]
      } else if (tab === 'Rates & sources') { seen[`rate-${drop}`] = [x + 300, y + 160, 450, 30]; seen.rate = [x + 600, y + 162, 60, 24] } else if (ticked !== null) {
        seen[`got-${drop}`] = [x + 300, y + 200, 160, 24]; seen['save-kill'] = [x + 300, y + 260, 80, 24]; seen['cancel-kill'] = [x + 400, y + 260, 80, 24]
      } else own.kills[id].forEach((_, i) => { seen[`kill-${i}`] = [x + 300, y + 160 + i * 30, 450, 28] })
      if (tab === 'My kills' && ticked === null) seen.when = [x + 305, y + 162 + (own.kills[id].length - 1) * 30, 60, 24]
      if (note) seen['note-undo'] = [x + 100, y + 650, 60, 24]
      if (lines) {
        lines.words.forEach((l, i) => { words[l] = [x + 650, y + 300 + i * 30, 150, 24] })
        if (lines.units) all.forEach((u, i) => { seen[u] = [x + 650 + i * 80, y + 480, 70, 24] })
      }
    }
    places = { ...dock, ...seen, ...words }
    const log = Object.entries(words).filter(w => w[0] === 'Log a kill'); where(dock, log, 'dock'); where(seen, Object.entries(words).filter(w => w[0] !== 'Log a kill'))
  }
  const kills = () => own.kills[id]
  const undo = (does, back) => { does(); save(); note = () => { if (how !== 'no-undo') back(); save() } }
  function pick (l) {
    lines = null
    if (l === 'Leave out') { own.dropToggles = { [id]: { [drop]: false } }; save() }
    if (l === "Back to poe.ninja's price") { delete own.customPrices[drop]; save() }
    if (l === 'Remove kill') { const k = kills().at(-1); undo(() => kills().pop(), () => kills().push(k)) }
  }
  function inWindow () {
    if (on('close')) { window = false; if (how === 'forgets') { own.selected = null; other = true } } else if (on('leave')) undo(() => { own.dropToggles = { [id]: { [drop]: false } } }, () => { own.dropToggles[id] = {} })
    else if (on('cost')) { typing = 'price'; text = '' } else if (on('rate')) { typing = 'rate'; text = '' } else if (on('log-kill')) { tab = 'My kills'; ticked = false } else if (on(`got-${drop}`)) ticked = !ticked
    else if (on('save-kill')) { kills().push({ ts: Date.now(), drops: ticked && how !== 'no-drop' ? [{ name: drop, qty: 1 }] : [] }); ticked = null; save() } else if (on('cancel-kill')) { if (how === 'cancel-saves') { kills().push({ ts: Date.now(), drops: [] }); save() } ticked = null } else for (const t of ['Drops', 'My kills', 'Rates & sources']) if (on(`tab-${t}`)) { tab = t; typing = null }
  }
  function click () {
    const l = lines?.words.find(on), u = lines?.units && all.find(on)
    if (l) pick(l)
    else if (u) { if (how !== 'unit-lost') config.woke.priceUnit = { ...config.woke.priceUnit, [`poe${game}`]: UNIT[u] }; save() } else if (menu && on('Log a kill')) { menu = false; window = true; own.selected = id; tab = 'My kills'; ticked = false; save() } else if (note && on('note-undo')) { note(); note = null } else if (window && inside(mouse, W)) { lines = null; inWindow() } else if (front) gets('click')
  }
  function right () {
    if (hover) { menu = true; hover = false } else if (window && inside(mouse, W)) {
      const units = (on('cost') || on('entry') || how === 'units-anywhere') && how !== 'no-units'
      lines = on('when') ? { words: ['Remove kill'] } : on(`drop-${drop}`) ? { words: ['Leave out', ...(own.customPrices?.[drop] ? ["Back to poe.ninja's price"] : [])], units } : { words: units ? [] : ['Hide window'], units }
    }
  }
  function enter () {
    if (typing === 'price') (own.customPrices ??= {})[drop] = +text
    if (typing === 'rate') own.rates = { [id]: { [drop]: +text / (how === 'rate-whole' ? 1 : 100) } }
    typing = null; save()
  }
  const app = {
    get front () { return front },
    set front (v) { front = v; setImmediate(draw) },
    heard (what, rest) {
      const n = rest.split(' ').map(Number)
      if (['move', 'click', 'right'].includes(what)) {
        mouse = n
        hover = here() && !menu && (inside(mouse, ICON) || (hover && inside(mouse, CARD)))
        if (menu && !inside(mouse, places['menu boss-runs'])) menu = false
        if (how === 'card-leaks' && hover) gets('move')
      }
      if (what === 'click') click()
      if (what === 'right') right()
      if (what === 'wheel' && window && on('run-time')) { own.runSeconds = { [id]: (own.runSeconds?.[id] ?? 180) + (n[0] < 0 ? -10 : 10) }; save() }
      if (what === 'type') { if (typing) text += rest; else typed = rest }
      if (what === 'key' && rest === 'Enter') { if (typing) enter(); else if (typed === 'boss runs') { window = true; typed = '' } }
      if (what === 'key' && rest === 'Escape') { if (lines) lines = null; else if (typing) { if (how === 'escape-keeps') enter(); typing = null } }
      setImmediate(draw)
      if (what === 'enter' || what === 'leave') return 'true'
    }
  }
  setInterval(() => {
    const now = fs.readFileSync(client, 'utf8'), said = now.slice(read)
    read = now.length
    for (const l of said.split('\r\n')) { const to = /Generating level \d+ area "(\w+)"/.exec(l); if (to) area = to[1] }
    if (said) { if (!here()) hover = menu = false; draw() }
  }, 60)
  setTimeout(draw, 50)
  return app
}
