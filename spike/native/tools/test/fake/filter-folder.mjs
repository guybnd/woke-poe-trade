// A made-up loot filter for the parts of parts/filter-folder.mjs that need no page: it saves into the game's
// folder and reads the game's settings there. `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'

const { WOKE_NATIVE_KEPT: kept, WOKE_TEST_HOME: user } = process.env
const PUBLIC = path.join(import.meta.dirname, '../../../../../renderer/public/sounds')
const NAME = 'Loot filter (woke)', LINE = `Enter paste[/itemfilter ${NAME}] Enter Enter Up Up Esc`
const read = f => { try { return fs.readFileSync(f, 'utf8') } catch { return null } }

export default ({ game, how, say, where, gets }) => {
  const folder = path.join(user, 'Documents/My Games', game === 2 ? 'Path of Exile 2' : 'Path of Exile'), file = path.join(folder, `${NAME}.filter`), ini = path.join(folder, game === 2 ? 'poe2_production_Config.ini' : 'production_Config.ini')
  const set = path.join(kept, 'loot', `poe${game}`, 'settings.json'), wrote = path.join(kept, 'wrote.txt'), client = path.join(kept, `Client${game}.txt`)
  const edits = JSON.parse(read(set) ?? '{}').edits ?? [], pack = fs.readdirSync(PUBLIC).map(d => path.join(PUBLIC, d)).find(d => fs.existsSync(path.join(d, '3uniques.mp3')))
  let open = false, steps = false, hover = false, uses = {}, sent = null, at = fs.statSync(client).size, boxes = {}
  const look = () => {
    const t = read(ini) ?? '', get = k => new RegExp(`^${k}=(.*)$`, 'm').exec(t)?.[1].trim()
    uses = { name: get('item_filter'), loaded: get('item_filter_loaded_successfully') }
  }
  const outside = () => how !== 'blind' && read(file) !== null && read(file) !== read(wrote)
  const failed = () => (uses.name && uses.loaded !== uses.name && how !== 'no-failed') || how === 'always-failed'
  const other = () => read(wrote) !== null && !outside() && uses.name && uses.name !== `${NAME}.filter` && uses.name !== sent && how !== 'no-other' && uses.name
  const write = () => {
    const rules = edits.map(e => `Show # $type->${e.type} $tier->${e.tier}\n\tCustomAlertSoundOptional "${e.patch.sound.id}" 200\n`).join('')
    for (const { patch: { sound: { id } } } of edits) if (how === 'over-mine' || !fs.existsSync(path.join(folder, id))) {
      const all = fs.readFileSync(path.join(pack, id))
      if (how !== 'no-sounds') fs.writeFileSync(path.join(folder, id), how === 'half-sound' ? all.subarray(0, 900) : all)
    }
    if (how === 'all-sounds') fs.copyFileSync(path.join(pack, '3uniques.mp3'), path.join(folder, '3uniques.mp3'))
    const text = `# WOKE-LOOT-FILTER-EDITOR\n# woke-poe-trade's own loot filter, Regular, with 0 changes.\n${rules}${'Show\n'.repeat(3100)}Show # $type->woke->rest $tier->unknown\n\tSetBackgroundColor 100 0 100 255\n`
    fs.writeFileSync(file, text); fs.writeFileSync(wrote, text)
  }
  const reload = () => { app.front = true; open = false; sent = uses.name; gets(LINE); if (how === 'twice') gets(LINE) }
  const notes = () => [...(failed() ? ["The game couldn't load your filter. In Options › Game, press Reload."] : []), ...(other() ? [`The game is using "${other()}", not your saved copy.`] : [])]
  function draw () {
    const a = {}, w = {}
    if (open && !app.front) {
      Object.assign(a, { 'loot-filter': [100, 40, 1000, 600], ladder: [120, 100, 200, 20], close: [1070, 48, 20, 20], save: [400, 340, 60, 20] })
      if (steps) Object.assign(a, { 'new-file': [300, 140, 300, 150], done: [500, 260, 60, 20] })
      const bar = failed() ? "The game couldn't load your filter last time it tried." : outside() ? 'Your filter file was changed outside this app, so new prices wait.' : other() ? `Your changes won't show in game: it's using "${other()}", not your saved copy.` : null
      if (bar) w[`bar: ${bar}`] = [120, 70, 400, 20]
      if (bar && !failed() && !outside() && how !== 'no-button') a['use-mine'] = [600, 70, 80, 20]
    }
    where(a, w)
    const d = {}, dw = {}
    if (notes().length) { d['icon loot-filter'] = [10, 500, 40, 40]; if (hover) { d['card loot-filter'] = [60, 500, 300, 100]; notes().forEach((n, i) => { dw[n] = [70, 510 + i * 20, 280, 16] }) } }
    say(`dock where ${JSON.stringify({ areas: Object.entries(d), words: Object.entries(dw) })}`)
    boxes = a
  }
  const app = {
    overlay: true, front: true,
    heard (what, rest) {
      const [x, y] = rest.split(' ').map(Number), on = n => { const b = boxes[n]; return !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3] }
      if (what === 'move') hover = x >= 10 && x < 50 && y >= 500 && y < 540
      if (what === 'key' && rest === 'Alt+Shift+F') { open = true; app.front = false }
      if (what === 'key' && rest === 'Shift+Space') app.front = !app.front
      if (what === 'click') {
        if (steps) { if (on('done')) { steps = false; reload() } } else if (on('close')) open = false
        else if (on('save')) { const isNew = !fs.existsSync(file); write(); if (isNew) steps = true; else reload() } else if (on('use-mine')) { if (how !== 'dead') reload() }
      }
      draw()
      return ''
    }
  }
  setInterval(() => {
    const t = fs.readFileSync(client, 'utf8').slice(at)
    if (!t) return
    at += t.length
    if (/Generating level/.test(t)) { look(); if (how === 'overwrites' && outside()) write() }
    draw()
  }, 150)
  say(`filters where ${folder}`)
  look()
  if (how === 'over-at-start' && outside()) write()
  setTimeout(draw, 50)
  return app
}
