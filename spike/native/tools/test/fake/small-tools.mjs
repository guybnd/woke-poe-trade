// A made-up League mechanics, Regex library and Scrying, for the parts of parts/small-tools.mjs that show no site.
// `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'

const kept = process.env.WOKE_NATIVE_KEPT, repo = path.join(import.meta.dirname, '../../../../..')
const inside = ([x, y], b) => !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]
const WINDOWS = { 'league mechanics': 'woke-mechanics', 'regex library': 'woke-regex-library', scrying: 'woke-scrying' }
const SAVED = { 1: ['Deafening Essence of Greed', 'Shrieking Essence of Anger'], 2: ['Sanguine Iron', 'Sovereign Iron'] }
const MECHANICS = { 1: ['delve', 'expedition', 'harvest', 'essence', 'delirium', 'ritual', 'betrayal'], 2: ['conquerors', 'breach', 'delirium', 'ritual', 'expedition', 'abyss'] }
const MAPS = ['Mesa Map', 'Tower Map', 'Strand Map', 'Cemetery Map', 'Park Map', 'Grotto Map', 'Pier Map']

/** Two names of the saved prices that this game has there. */
function named (game) {
  const text = game === 1 ? fs.readFileSync(path.join(repo, 'testing/fixtures/native/overviews.json'), 'utf8') : fs.readFileSync(path.join(repo, 'testing/fixtures/poe2-ninja/Forgemarks.json'), 'utf8')
  const all = [...text.matchAll(/"name":\s*"([^"\\]+)"/g)].map(m => m[1])
  return SAVED[game].every(n => all.includes(n)) ? SAVED[game] : all.slice(0, 2)
}

export default ({ game, how, say, gets }) => {
  const file = path.join(kept, 'apt-data/config.json'), client = path.join(kept, `Client${game}.txt`), config = JSON.parse(fs.readFileSync(file, 'utf8'))
  const tool = type => config.widgets.find(w => w.wmType === type)
  const mech = tool('woke-mechanics'), scry = tool('woke-scrying'), lib = tool('woke-regex-library'), shelf = game === 2 ? (lib.poe2 ??= {}) : lib
  mech.tab ??= MECHANICS[game][0]; shelf.entries ??= []
  if (!shelf.entries.length) shelf.entries.push({ id: 1, name: 'Six links', text: 'x', category: '' })
  const save = () => { if (how !== 'not-saved') fs.writeFileSync(file, JSON.stringify(config)) }
  save()
  const names = named(game)
  let front = true, mouse = [5, 5], open = null, typed = '', field = null, filter = '', form = null, clip = '', gone = null, here = null, board = false, orb = null, read = fs.existsSync(client) ? fs.statSync(client).size : 0, areas = [], dock = {}
  const put = (n, b) => areas.push([n, b]), all = n => areas.filter(a => a[0] === n).map(a => a[1]), on = n => all(n).some(b => inside(mouse, b))
  const X = 100, Y = 100

  function mechanics () {
    const wide = mech.railNames ? 720 : 640
    put('woke-mechanics', [X, Y, wide, 520]); put('close', [X + wide - 24, Y + 2, 20, 20]); put('mechanics', [X, Y + 30, 50, 460]); put('names', [X, Y + 490, 50, 24])
    MECHANICS[game].forEach((m, i) => put(`mechanic-${m}`, [X + 4, Y + 34 + i * 44, 40, 40]))
    put('tips', [X + 400, Y + 40, 200, 24]); if (mech.tipsOpen) put('tips-list', [X + 400, Y + 70, 200, 90])
    if (mech.tab === 'betrayal') {
      put('slot-Aisling|0', [X + 60, Y + 60, 300, 24]); put('star', [X + 62, Y + 62, 20, 20]); put('board', [X + 60, Y + 400, 90, 24])
      for (const s of mech.betrayalStars ?? []) put(`goal-${s}`, [X + 400, Y + 200, 200, 24])
      if (board) { all('woke-mechanics')[0][2] += 600; put('board-shut', [X + 1200, Y + 32, 20, 20]); for (let i = 0; i < 30; i++) put(`cell-${i}`, [X + 650 + (i % 6) * 90, Y + 60 + Math.floor(i / 6) * 60, 80, 50]) }
      return
    }
    put('skip-thin', [X + 60, Y + 34, 140, 20]); put('group-0', [X + 60, Y + 60, 300, 200])
    if (how !== 'no-prices') names.forEach((n, i) => put(`${n}-`, [X + 60, Y + 90 + i * 28, 200, 24]))
  }
  function library () {
    put('woke-regex-library', [X, Y, 352, 600]); put('close', [X + 328, Y + 2, 20, 20]); put('filter', [X + 6, Y + 30, 240, 26]); put('new', [X + 280, Y + 30, 60, 26])
    put('list', [X, Y + 60, 352, 400])
    if (form) { put('form', [X, Y + 460, 352, 130]); put('form-name', [X + 6, Y + 466, 330, 24]); put('form-text', [X + 6, Y + 494, 330, 24]); put('form-save', [X + 270, Y + 560, 60, 24]) }
    shelf.entries.filter(e => how === 'no-filter' || `${e.name} ${e.text}`.toLowerCase().includes(filter)).forEach((e, i) => {
      const at = [X + 4, Y + 64 + i * 50, 340, 46]
      put(`saved-${e.id}`, at)
      if (inside(mouse, at)) put('remove', [X + 290, at[1] + 10, 20, 20])
      put('copy', [X + 316, at[1] + 10, 22, 22])
    })
    if (gone) put('note-undo', [X + 250, Y + 570, 80, 24])
  }
  function scrying () {
    put('woke-scrying', [X, Y, 700, 628]); put('close', [X + 676, Y + 2, 20, 20]); put('sort', [X + 8, Y + 30, 200, 24])
    MAPS.forEach((m, i) => put(`map-${m}`, [X + 4, Y + 70 + i * 40, 250, 38]))
    const map = scry.selected && how !== 'forgets' ? scry.selected : MAPS[0]
    put(`detail-${how === 'other-map' ? MAPS[0] : map}`, [X + 260, Y + 60, 430, 500]); put('card-The Doctor', [X + 260, Y + 200, 430, 28])
    if (orb === map) { put('orb', [X + 400, Y + 100, 60, 24]); put('on-trade', [X + 500, Y + 100, 90, 24]) } else put('orb-price', [X + 400, Y + 100, 60, 24])
  }
  function draw () {
    areas = []; dock = {}
    if (here) dock['icon mechanics'] = [900, 1300, 40, 40]
    if (here && inside(mouse, [900, 1300, 40, 40])) dock['card mechanics'] = [800, 1000, 304, 280]
    if (!front) { put('all-tools', [10, 200, 40, 40]); if (field === 'all') put('popup', [60, 200, 300, 300]) }
    if (!front && open) ({ 'woke-mechanics': mechanics, 'woke-regex-library': library, 'woke-scrying': scrying })[open]()
    say(`overlay where ${JSON.stringify({ areas, words: [] })}`)
    say(`dock where ${JSON.stringify({ areas: Object.entries(dock) })}`)
  }
  setInterval(() => {
    const size = fs.existsSync(client) ? fs.statSync(client).size : 0
    if (size <= read) return
    const said = fs.readFileSync(client).subarray(read).toString(); read = size
    if (/Strange Voice: /.test(said)) { here = 'delirium'; if (how !== 'stays') { mech.tab = here; save() } }
    if (/Hideout/.test(said) && how !== 'icon-stays') here = null
    draw()
  }, 60)

  function click () {
    if (front) return
    if (on('all-tools')) { field = 'all'; typed = ''; return }
    field = null
    if (on('close')) { open = null; return }
    if (open === 'woke-mechanics') {
      const m = MECHANICS[game].find(m => on(`mechanic-${m}`)), star = 'Aisling|0'
      if (m) mech.tab = m
      else if (on('skip-thin')) mech.skipThin = mech.skipThin === false
      else if (on('tips')) { if (how !== 'no-tips') mech.tipsOpen = !mech.tipsOpen } else if (on('names')) mech.railNames = !mech.railNames
      else if (on('star')) mech.betrayalStars = mech.betrayalStars?.length ? [] : [star]
      else if (on('board-shut')) board = how === 'board-stays'
      else if (on('board')) board = true
      save()
    } else if (open === 'woke-regex-library') {
      const e = shelf.entries.find(e => on(`saved-${e.id}`))
      if (on('filter')) field = 'filter'
      else if (on('new')) { form = { name: '', text: '' }; field = 'text' } else if (on('form-name')) field = 'name'
      else if (on('form-text')) field = 'text'
      else if (on('form-save')) { shelf.entries.push({ id: 40, ...form, category: '' }); form = null; save() } else if (on('note-undo')) { if (how !== 'no-undo') shelf.entries.push(gone); gone = null; save() } else if (on('copy')) clip = how === 'no-copy' ? clip : e.text
      else if (on('remove')) { gone = e; shelf.entries = shelf.entries.filter(x => x !== e); save() } else if (e) { front = true; for (let i = how === 'twice' ? 2 : 1; i--;) gets(`Ctrl+F paste[${e.text}] Enter`) }
    } else if (open === 'woke-scrying') {
      const m = MAPS.find(m => on(`map-${m}`))
      if (m) scry.selected = m; else if (on('sort')) scry.sort = 'payback'; else if (on('orb-price') && how !== 'no-orb') orb = scry.selected ?? MAPS[0]
      save()
    }
  }
  const type = what => { if (field === 'all') typed = what; else if (field === 'filter') filter = what; else if (form && field) form[field] = what }
  const app = {
    get front () { return front },
    set front (v) { front = v; setImmediate(draw) },
    heard (what, rest) {
      let told = ''
      if (['move', 'click'].includes(what)) mouse = rest.split(' ').map(Number)
      if (what === 'clip') { if (!rest) return clip; clip = rest; return 'true' }
      if (what === 'click') { draw(); click() }
      if (what === 'type') type(rest)
      if (what === 'key' && rest === 'Delete') type('')
      if (what === 'key' && rest === 'Enter' && field === 'all') { open = WINDOWS[typed] ?? open; field = null }
      if (what === 'enter' || what === 'leave') told = 'true'
      setImmediate(draw)
      return told
    }
  }
  setTimeout(draw, 50)
  return app
}
