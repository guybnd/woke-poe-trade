// A made-up loot filter for the parts of parts/loot-editor.mjs that never open its window: its icon with the levels
// on its card, the steps for a new file, and the Reload key. `how` has it do one thing wrong. It has no tools' page.
import fs from 'node:fs'
import path from 'node:path'

const { WOKE_NATIVE_KEPT: kept, WOKE_TEST_HOME: user } = process.env
const NAME = 'Loot filter (woke)', LINE = `Enter paste[/itemfilter ${NAME}] Enter Enter Up Up Esc`
const LEVELS = ['Soft', 'Regular', 'Semi-strict', 'Strict', 'Very strict', 'Uber strict', 'Uber plus']
const ICON = [900, 1000, 40, 40], CARD = [800, 800, 384, 200], STEPS = [100, 40, 400, 300] // Within the picture, which is 640 by 360.

export default ({ game, how, say, where, gets }) => {
  const folder = path.join(user, 'Documents/My Games', game === 2 ? 'Path of Exile 2' : 'Path of Exile'), file = path.join(folder, `${NAME}.filter`), set = path.join(kept, 'loot', `poe${game}`, 'settings.json')
  const known = fs.existsSync(set)
  let window = false, ready = known, waits = false, steps = false, hover = false, all = {}
  const write = level => {
    fs.mkdirSync(path.dirname(set), { recursive: true })
    fs.writeFileSync(file, `# WOKE-LOOT-FILTER-EDITOR\n# woke-poe-trade's own loot filter, ${LEVELS[level]}, with 0 changes.\n${'Show\n'.repeat(how === 'half' ? 10 : 3100)}Show # $type->woke->rest $tier->unknown\n\tSetBackgroundColor 100 0 100 255\n`)
    fs.writeFileSync(set, JSON.stringify({ savedLevel: level }))
    steps = how !== 'no-steps'; waits = true
    if (how === 'types-early') gets(LINE)
  }
  const load = () => { waits = false; app.front = true; gets(LINE); if (how === 'twice') gets(LINE) }
  function tell () {
    const up = !app.front, d = {}, a = {}
    // As the app: over the game only with something to do.
    if (ready && (up || waits)) d['icon loot-filter'] = ICON
    if (ready && hover) {
      d['card loot-filter'] = CARD
      LEVELS.forEach((_, i) => { a[`level-${i}`] = [810 + i * 50, 830, 45, 24] })
      if (waits) a.reload = [810, 900, 80, 24]
    }
    if (up && window) Object.assign(a, { 'loot-filter': [100, 40, 1000, 600], ladder: [120, 100, 200, 20], save: [120, 300, 60, 20], close: [1070, 48, 20, 20] })
    if (steps && (up || how === 'over-the-game') && (how !== 'needs-window' || window)) Object.assign(a, { 'new-file': STEPS, later: [320, 300, 60, 24], done: [390, 300, 100, 24] })
    say(`dock where ${JSON.stringify({ areas: Object.entries(d), words: [] })}`)
    where(all = a)
  }
  const app = {
    overlay: true, front: true,
    heard (what, rest) {
      const [x, y] = rest.split(' ').map(Number), within = b => !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3], on = n => within(all[n])
      if (what === 'move') hover = within(ICON) || (hover && within(CARD))
      if (what === 'key' && rest === 'Shift+Space') { app.front = !app.front; if (app.front && how === 'lost') steps = false }
      if (what === 'key' && rest === 'Alt+Shift+F') { window = ready = true; app.front = false }
      if (what === 'key' && rest === 'Alt+L') { if (how !== 'dead-key') load(); if (how === 'opens') { window = true; app.front = false } }
      if (what === 'click') {
        const level = LEVELS.findIndex((_, i) => on(`level-${i}`))
        if (steps && on('later')) { if (how !== 'dead') steps = false } else if (steps && on('done')) { steps = false; load() } else if (level >= 0) write(level)
        else if (on('reload')) load()
        else if (on('save')) write(1)
        else if (on('close')) window = false
      }
      tell()
      return ''
    },
    picture: () => (steps && !app.front && how !== 'unseen' ? [60, 50, 40] : [10, 10, 10])
  }
  say(`filters where ${folder}`)
  if (known && how !== 'unread') setTimeout(() => say(`loot filter read: PoE ${how === 'other-game' ? 3 - game : game}, ${NAME}.filter`), 300)
  setTimeout(tell, 50)
  return app
}
