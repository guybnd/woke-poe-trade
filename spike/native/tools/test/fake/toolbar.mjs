// A made-up toolbar for the parts of parts/toolbar.mjs that don't ask the tools' page: icons that come with
// the game's log, their cards, menus and pins. `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'

const kept = process.env.WOKE_NATIVE_KEPT, KEY = 'Ctrl + Alt + J'
const LEVELS = ['Soft', 'Regular', 'Semi-strict', 'Strict', 'Very strict', 'Uber strict', 'Uber plus']
const inside = ([x, y], b) => !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]

export default ({ game, how, say, where, gets }) => {
  const client = path.join(kept, `Client${game}.txt`), pins = path.join(kept, 'pins.json'), config = path.join(kept, 'apt-data/config.json')
  const loot = path.join(kept, 'loot', `poe${game}`, 'settings.json')
  let read = fs.statSync(client).size, home = false, area = '', offer = null, gone = new Set(), taken = process.env.PRESS_TAKE === 'Ctrl+Alt+J', warned = false
  let mouse = [5, 5], open = null, menu = null, pin = null, fading = false, fade = 60, level = 1, rested = 0, settled = null
  // A place for maps and one for hideouts: the one it has where the other isn't set yet.
  const spots = { false: [1500, 300], true: null }, spot = () => spots[home] ?? spots[!home]

  const icons = () => {
    const out = ['whats-new', 'loot-filter']
    if (offer) out.push('trade')
    if (/Shaper|Abyss/.test(area)) out.push('boss-runs')
    if (game === 1) out.push('challenges')
    if (/Tropical/.test(area) || (how === 'icon-stays' && area)) out.push('wickerman')
    if (warned) out.unshift('toolkit')
    return out.filter(i => !gone.has(i))
  }
  const place = id => [900 + icons().indexOf(id) * 50, 1300, 40, 40]
  const card = id => [900, 900, 400, 390].map((v, i) => (i ? v : v + icons().indexOf(id) * 50))
  const pinned = () => pin && [...spot(), 300, 200]
  function tell () {
    const dock = {}, seen = {}, words = {}, said = {}
    for (const i of icons()) dock[`icon ${i}`] = place(i)
    if (open) {
      const [x, y] = dock[`card ${open}`] = card(open)
      if (open === 'trade') words['Invite'] = [x + 10, y + 60, 60, 20]
      if (open === 'wickerman') words['Primate Foot'] = [x + 10, y + 60, 90, 20]
      if (open === 'toolkit') said[how === 'no-key' ? 'A hotkey is taken' : `${KEY} is used by another program`] = [x + 10, y + 40, 300, 20]
      if (open === 'challenges') seen.synced = [x + 300, y + 4, 60, 20]
      if (open === 'loot-filter') { LEVELS.forEach((_, i) => { seen[`level-${i}`] = [x + 10 + i * 50, y + 80, 40, 24] }); said[LEVELS[level]] = [x + 10, y + 40, 100, 20] }
      if (seen.synced && inside(mouse, seen.synced)) seen['tip Synced from your profile 4m ago.'] = [x, y - 30, 300, 24]
    }
    if (menu) {
      const [x, y] = dock[`menu ${menu}`] = [card(menu)[0], 1100, 200, 180]
      seen['pin-card'] = [x, y, 200, 30]; seen['dismiss-0'] = [x, y + 60, 200, 30]
    }
    if (pin) {
      const [x, y] = dock['pin whats-new'] = pinned()
      Object.assign(seen, { 'pin-head': [x, y, 220, 26], 'pin-fade': [x + 230, y, 26, 26], 'pin-close': [x + 270, y, 26, 26], 'seen-one': [x + 270, y + 60, 20, 20] })
      if (fading) said[`${fade}%`] = [x + 200, y + 30, 40, 16]
    }
    where(dock, words, 'dock'); where(seen, said)
    places = { ...dock, ...seen, ...words }
  }
  let places = {}, front = true, opened = 0, /** Where the open overlay last saw the mouse. */ stood = ''
  const on = name => inside(mouse, places[name])
  /** A pin takes the mouse once it rested on it, or with the overlay open. */
  const held = () => inside(mouse, pinned()) && (!app.front || (rested && Date.now() - rested > 900))
  function moved (to) {
    if (!app.front) { if (how === 'same-pixel' && String(to) === stood) return; stood = String(to) }
    const was = inside(mouse, pinned()), id = icons().find(i => inside(to, place(i)))
    mouse = to
    if (!inside(to, pinned())) { rested = 0; fading = false } else if (!was || !rested) rested = Date.now()
    if (id) { open = id; menu = null } else if (open && !inside(to, card(open)) && how !== 'card-stays') open = null
    if (menu && !inside(to, places[`menu ${menu}`]) && !id) menu = null
  }
  const save = () => { fs.mkdirSync(path.dirname(loot), { recursive: true }); fs.writeFileSync(loot, JSON.stringify({ strictness: LEVELS[level] })) }
  const step = by => { level = Math.max(0, Math.min(6, level + by)); if (how !== 'not-saved') { clearTimeout(settled); settled = setTimeout(save, 200) } }
  function click () {
    if (menu && on('dismiss-0')) { gone.add(menu); menu = null } else if (menu && on('pin-card')) { pin = how !== 'no-pin'; menu = null } else if (inside(mouse, pinned())) {
      if (!held()) return how === 'swallows' ? undefined : gets('click')
      if (on('pin-close')) pin = null
      else if (on('pin-fade')) fading = !fading
      else if (on('seen-one')) { const c = JSON.parse(fs.readFileSync(config, 'utf8')); (c.woke.seenNews ??= []).push('one'); fs.writeFileSync(config, JSON.stringify(c)) }
    } else if (open && inside(mouse, card(open))) {
      if (on('Invite')) { gets('/invite'); gets(offer) }
      const l = LEVELS.findIndex((_, i) => on(`level-${i}`))
      if (open === 'loot-filter' && l >= 0) step(l - level)
      if (how === 'leaks') gets('click')
    } else if (app.front) gets('click')
  }
  const app = {
    get front () { return front },
    set front (on) { front = on; if (!on && how === 'opens-blind') { open = null; setImmediate(tell) } if (!on && how === 'blinks' && ++opened === 4) setTimeout(() => { const was = open; open = null; tell(); setTimeout(() => { open = was; tell() }, 150) }, 1200) },
    heard (what, rest) {
      const n = rest.split(' ').map(Number)
      if (['move', 'click', 'right', 'drag'].includes(what)) moved(n.slice(0, 2))
      if (what === 'click') click()
      if (what === 'right') { const id = icons().find(i => inside(mouse, place(i))); if (id) { menu = id; open = null } else gets('right') }
      if (what === 'wheel') {
        const by = n[0] < 0 ? 1 : -1
        if (on('pin-fade') && held()) fade -= by * 5
        else if (open === 'loot-filter') step(by)
      }
      if (what === 'drag' && on('pin-head') && held()) { const s = spot(); spots[home] = [s[0] + n[2] - n[0], s[1] + n[3] - n[1]]; if (how === 'one-place') spots[!home] = spots[home]; fs.writeFileSync(pins, '{"whats-new":{}}'); mouse = n.slice(2) }
      if (what === 'key' && /^(Up|Down)$/.test(rest) && fading) fade += (rest === 'Up' ? 1 : -1) * (how === 'by-one' ? 1 : 5)
      let told
      if (what === 'take') { taken = true; told = 'true' }
      if (what === 'give') { taken = false; told = 'true' }
      if (what === 'leave') { app.front = false; told = 'true' }
      if (what === 'enter') { app.front = true; say(`game: ${rest}`); keys(); told = 'true' }
      setImmediate(tell)
      return told
    },
    picture: () => [10, 10, 10]
  }
  function keys () {
    if (taken) say(how === 'silent' ? 'hotkeys: fine' : `hotkeys taken: ${KEY}`)
    if (taken || how !== 'warns-on') warned = taken
  }
  setTimeout(() => { keys(); tell() }, 50)
  setInterval(() => {
    const now = fs.readFileSync(client, 'utf8'), said = now.slice(read)
    read = now.length
    for (const l of said.split('\r\n')) {
      const to = /Generating level \d+ area "(\w+)"/.exec(l)
      if (to) { area = to[1]; home = /Hideout/.test(area); if (how !== 'stays-gone') gone = new Set() }
      const who = /@From (\w+):/.exec(l)
      if (who) offer = who[1]
    }
    if (said) tell()
  }, 40)
  return app
}
