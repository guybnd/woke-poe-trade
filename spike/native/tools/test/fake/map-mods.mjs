// A made-up Map mods and its card, for the parts of parts/map-mods.mjs. `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'

const kept = process.env.WOKE_NATIVE_KEPT
const inside = ([x, y], b) => !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]
const MODS = { 1: ['Monsters are Hexproof', 'Players are Cursed with Temporal Chains', 'Area contains two Unique Bosses', 'Monsters fire # additional Projectiles', 'Monsters reflect #% of Physical Damage', 'Players cannot Regenerate Life', 'Monsters are Unwavering'], 2: ['#% maximum Player Resistances', 'Monster Damage Penetrates #% Elemental Resistances', 'Monsters have #% increased Critical Hit Chance', 'Area has patches of Ignited Ground', 'Players are periodically Cursed', 'Monsters are Armoured', 'Monsters are Evasive'] }
const TABS = { 1: ['Maps', 'Heist', 'Charts', 'Planner'], 2: ['Waystones', 'Tablets', 'Planner', 'Juice', 'Trials', 'Expedition'] }

export default ({ game, how, say, where, gets }) => {
  const file = path.join(kept, 'apt-data/config.json'), config = JSON.parse(fs.readFileSync(file, 'utf8'))
  const tool = type => { let w = config.widgets.find(w => w.wmType === type); if (!w) config.widgets.push(w = { wmId: 900 + config.widgets.length, wmType: type }); return w }
  const own = tool('woke-map-mods'), card = tool('woke-map-check'), lib = tool('woke-regex-library')
  if (game === 1) { own.activeProfile ??= 1; own.profiles ??= [{ id: 1, name: 'Default', ratings: {}, mins: {} }] } else { own.poe2 ??= {}; own.poe2.waystone ??= { ratings: {}, mins: {} } }
  const at = game === 1 ? own.profiles[0] : own.poe2.waystone, shelf = game === 1 ? lib : (lib.poe2 ??= {})
  shelf.entries ??= []
  const save = () => { if (how !== 'not-saved') fs.writeFileSync(file, JSON.stringify(config)) }
  let front = true, mouse = [900, 500], open = false, up = false, tab = TABS[game][0], typed = '', field = null, find = '', saving = null, item = '', places = {}, clip = '', drawn = {}
  const goal = game === 1 ? 'quantity' : 'rarity', on = name => inside(mouse, places[name])
  const listed = () => MODS[game].filter(m => m.toLowerCase().includes(find))
  const search = () => { const bad = MODS[game].filter(m => at.ratings[m] === 'deadly').map(m => m.slice(-4)); return [bad.length && how !== 'old-search' ? `"!${bad.join('|')}"` : '', at.mins[goal] ? `"${at.mins[goal]}.%"` : ''].filter(Boolean).join(' ') }
  const spot = () => card.at && how !== 'forgets-place' ? card.at : [mouse[0] + 30 > 1300 ? 200 : mouse[0] + 30, 100]
  function draw () {
    const a = {}, w = []
    if (open && !front) {
      a['woke-map-mods'] = [100, 60, 900, 800]; a.close = [970, 62, 20, 20]
      TABS[game].forEach((t, i) => { a[`tab-${t}`] = [110 + i * 110, 90, 90, 20]; w.push([t, a[`tab-${t}`]]) })
      if (tab === TABS[game][0]) {
        a.find = [110, 130, 300, 24]; if (find) a.clear = [380, 132, 20, 20]
        listed().forEach((m, i) => { a[`rate-${i + 1}`] = [110, 200 + i * 30, 40, 18]; w.push([m, [160, 200 + i * 30, 300, 18]]) })
        a['stash-search'] = [600, 130, 380, 60]; w.push([search() || 'Rate mods', [610, 135, 300, 20]])
        ;['copy', 'paste', 'save'].forEach((n, i) => { a[n] = [600 + i * 90, 200, 80, 24] })
        a[`min-${goal}`] = [700, 300, 80, 24]
        if (saving) { a['save-box'] = [600, 230, 380, 30]; a['save-it'] = [900, 232, 60, 24] }
      } else for (let i = 0; i < 6; i++) w.push([`${how === 'same-tabs' && tab !== 'Planner' ? 'Other' : tab} row ${i}`, [160, 200 + i * 30, 300, 18]])
    }
    if (up && (!front || how === 'card-stays')) {
      const [x, y] = card.now
      a['woke-map-check'] = [x, y, 400, 500]; a.title = [x, y, 400, 26]
      const map = /Map|Waystone|Tablet/.test(item)
      if (map) {
        const mods = /Tablet/.test(item) ? ['Map contains an additional Remnant'] : MODS[game].slice(0, 5)
        a.verdict = [x + 10, y + 40, 90, 44]; w.push([how !== 'always-safe' && mods.some(m => at.ratings[m] === 'deadly') ? 'Dangerous' : 'Safe', a.verdict])
        mods.forEach((m, i) => { a[`rate-${i}`] = [x + 10, y + 120 + i * 30, 40, 18]; w.push([m, [x + 60, y + 120 + i * 30, 300, 18]]) })
      } else w.push([how === 'any-item' ? 'Nothing' : "That item isn't a map.", [x + 10, y + 60, 300, 20]])
      a['to-map-mods'] = [x + 10, y + 470, 90, 20]; a['close-card'] = [x + 300, y + 470, 60, 20]
    }
    places = a; drawn = Object.fromEntries(w); where(a, drawn)
  }
  const toGame = () => { front = true; up = up && how === 'card-stays' }
  const paste = twice => { for (let i = 0; i < (twice ? 2 : 1); i++) gets(`Ctrl+F paste[${search()}] Enter`) }
  function rated () {
    const chip = Object.keys(places).find(n => /^rate-/.test(n) && on(n)), said = chip && Object.entries(drawn).find(([, b]) => b[1] === places[chip][1] && b[0] > places[chip][0])
    if (!said) return
    at.ratings[said[0]] = how === 'wrong-rating' ? 'warn' : 'deadly'; save()
  }
  function click () {
    if (up && on('woke-map-check')) {
      if (on('close-card')) toGame(); else if (on('to-map-mods')) { up = false; open = true } else rated()
      return
    }
    if (!open || front) return
    field = null
    if (on('close')) open = false
    else if (on('find')) field = 'find'
    else if (on('clear')) find = ''
    else if (on('copy')) { if (how !== 'no-copy') clip = search() } else if (on('paste')) { front = true; paste(how === 'pastes-twice') } else if (on('save-it')) {
      const had = shelf.entries.find(e => e.text === search())
      if (had && how !== 'saves-twice') had.name = saving; else shelf.entries.push({ id: 70 + shelf.entries.length, name: saving, text: search(), category: 'Maps' })
      saving = null; save()
    } else if (on('save')) { saving = ' '; field = 'name' } else if (on(`min-${goal}`)) field = 'min'
    else { const t = TABS[game].find(t => on(`tab-${t}`)); if (t) tab = t; else rated() }
  }
  const app = {
    get front () { return front },
    set front (v) { if (v) toGame(); else front = false; setImmediate(draw) },
    heard (what, rest) {
      if (['move', 'click'].includes(what)) mouse = rest.split(' ').map(Number)
      if (what === 'item') item = fs.readFileSync(rest, 'utf8')
      if (what === 'clip') { if (!rest) return clip; clip = rest; return 'true' }
      if (what === 'click') click()
      if (what === 'drag') { const [x, y, to, down] = rest.split(' ').map(Number); if (up && inside([x, y], places.title)) { card.now = [card.now[0] + to - x, card.now[1] + down - y]; card.at = card.now; save() } }
      if (what === 'type') {
        if (field === 'find') find = rest
        else if (field === 'min') { if (how !== 'needs-enter') at.mins[goal] = +rest; save() } else if (field === 'name') saving = rest
        else typed = rest
      }
      if (what === 'key') {
        if (rest === 'Delete' && field === 'min') { delete at.mins[goal]; save() }
        if (rest === 'Enter' && typed === 'map mods') { open = true; typed = '' }
        if (rest === 'Escape' && up) toGame()
        if (front && rest === 'Ctrl+Alt+J') { say('hotkey Ctrl + Alt + J'); paste(false) }
        if (front && rest === 'Alt+M') { say('hotkey Alt + M'); gets('Ctrl+C'); if (how === 'copies-twice') gets('Ctrl+C'); card.now = spot(); front = false; up = true; open = false }
      }
      setImmediate(draw)
      if (what === 'enter' || what === 'leave') return 'true'
    }
  }
  setTimeout(draw, 50)
  return app
}
