// A made-up loot filter for parts/loot-filter.mjs: its window, its item card, its keys, the files it writes and
// the prices it reads. `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'

const kept = process.env.WOKE_NATIVE_KEPT, web = process.env.WOKE_SAVED_WEB
const LEVELS = ['Soft', 'Regular', 'Semi-strict', 'Strict', 'Very strict', 'Uber strict', 'Uber plus'], NAME = 'Loot filter (woke)'
const LINE = `Enter paste[/itemfilter ${NAME}] Enter Enter Up Up Esc`, ORB = 'Orb of Annulment', FIRST = [100, 40, 1000, 600]
const read = f => { try { return fs.readFileSync(f) } catch { return null } }

export default ({ game, how, say, where, gets }) => {
  const folder = path.join(process.env.WOKE_TEST_HOME, 'Documents/My Games', game === 2 ? 'Path of Exile 2' : 'Path of Exile'), file = path.join(folder, `${NAME}.filter`)
  const settings = path.join(kept, 'loot', `poe${game}`, 'settings.json'), before = path.join(kept, 'filters-before'), client = path.join(kept, `Client${game}.txt`), placeFile = path.join(kept, 'loot-window.json'), config = path.join(kept, 'apt-data/config.json')
  const filter = JSON.parse(read(config) ?? '{"widgets":[]}').widgets.find(w => w.wmType === 'woke-loot-filter')
  const set = JSON.parse(read(settings) ?? '{"by":{"level":1},"strictAuto":{"on":true,"paused":false}}'), items = set.items ?? {}
  let box = JSON.parse(read(placeFile) ?? 'null') ?? [...FIRST], small = false, open = false, up = false, page = false, menu = null, steps = false, told = true, bar = null, dirty = false, read2 = fs.statSync(client).size
  let card = null, item = null, wide = 300, own = null, note = null, town = null, area = 83, auto = null, last = null, back = []
  const ours = () => read(file)?.toString().startsWith('# WOKE') && read(file)?.toString() === set.wrote
  const orb = () => {
    const f = path.join(web, game === 2 ? 'poe2-ninja/Currency.json' : 'native/overviews.json'), t = read(f)?.toString()
    if (!t) return 3
    const all = JSON.parse(t)
    let v = 0
    const walk = x => { if (!x || typeof x !== 'object') return; if (x.name === ORB && 'chaos' in x) v = x.chaos; if (x.id === 'annul' && 'primaryValue' in x) v = x.primaryValue * 20; for (const y of Object.values(x)) walk(y) }
    walk(all)
    return v > 20 ? 4 : 3
  }
  const text = () => {
    const rule = (name, n) => `${n ? 'Show' : 'Hide'} # $type->woke->currency $tier->s${n}\n\tBaseType == "${name}"\n`
    const all = `# WOKE-LOOT-FILTER-EDITOR\n# woke-poe-trade's own loot filter, ${LEVELS[set.by.level]}, with 0 changes.\n${rule(ORB, orb())}${rule('Chaos Orb', items['Chaos Orb'] ?? 4)}${rule('Sanguar Thread', items['Sanguar Thread'] ?? 4)}${'Show\n'.repeat(3100)}Show # $type->woke->rest $tier->unknown\n\tSetBackgroundColor 100 0 100 255\n`
    return how === 'half' ? all.slice(0, -60) : all
  }
  const keep = () => { fs.mkdirSync(path.dirname(settings), { recursive: true }); fs.writeFileSync(settings, JSON.stringify({ ...set, items })) }
  const write = () => { set.wrote = text(); fs.writeFileSync(file, set.wrote); set.savedLevel = set.by.level; dirty = false; keep() }
  const reload = () => { app.front = true; gets(LINE); if (how === 'twice') gets(LINE) }
  function save () {
    const there = read(file), isNew = !there
    if (there && !ours()) {
      if (how === 'overwrites') { /* no copy */ } else try {
        const dir = path.join(before, `poe${game}`)
        fs.mkdirSync(dir, { recursive: true })
        fs.writeFileSync(path.join(dir, '1.filter'), how === 'bad-copy' ? there.subarray(1) : there)
        fs.writeFileSync(path.join(dir, 'index.json'), '[]')
      } catch { bar = "The copy couldn't be made"; return }
    } else if (how === 'copies-again' && there) fs.writeFileSync(path.join(before, `poe${game}`, '2.filter'), there)
    write(); bar = null
    if (isNew) { steps = true; told = false; if (how === 'types-early') gets(LINE) } else if (told) reload()
  }
  const toLevel = (n, quiet) => { set.by.level = n; if (how !== 'not-saved') write(); if (!quiet && (town || how === 'types-in-map')) reload() }
  const says = () => { const n = built ?? 4; return n === 0 ? 'Hidden' : ['', 'Small', 'Normal', 'Decent', 'Big', 'Tink'][n] }
  // The step lit follows the filter as it was last built, a moment after the change; then the banner is there.
  let built = null, lag = null
  const build = () => { clearTimeout(lag); lag = setTimeout(() => { built = own ?? items[card] ?? 4; tell() }, 150) }

  const tall = () => built !== null && built !== (items[card] ?? 4)
  // The icon over the game, and the key that closed the overlay: with `lost-key` it counts as still held after a hover.
  let hover = false, closed = null, held = null
  const ICON = [40, 1000, 40, 40]
  function tell () {
    where(set.savedLevel === undefined ? {} : { 'icon loot-filter': ICON, ...(hover && !up ? { 'card loot-filter': [40, 850, 300, 140] } : {}) }, {}, 'dock')
    if (!up) return where({})
    const a = {}, w = {}
    const [x, y, bw] = box
    if (open) {
      a['loot-filter'] = small ? [x, y, 256, 40] : box
      a.small = [x + bw - 60, y + 8, 20, 20]; a.close = [x + bw - 30, y + 8, 20, 20]
      if (small) { a.small[0] = x + 196; a.close[0] = x + 226 } else {
        Object.assign(a, { how: [x + bw - 100, y + 8, 20, 20], ladder: [x + 20, y + 60, 210, 20], save: [x + 300, y + 300, 60, 20] })
        if (dirty) a.changes = [x + 20, y + 300, 60, 20]; else a.reload = [x + 200, y + 300, 60, 20]
        if (fs.existsSync(path.join(before, `poe${game}`))) a.before = [x + 160, y + 300, 20, 20]
        if (page) Object.assign(a, { 'filter-help': [x + 10, y + 60, 580, 270], 'help-close': [x + 400, y + 64, 40, 20] })
        if (steps) Object.assign(a, { 'new-file': [x + 200, y + 100, 300, 150], done: [x + 400, y + 220, 60, 20], later: [x + 330, y + 220, 60, 20] })
        if (!ours() && read(file) && !bar) w[`bar: ${set.wrote ? 'Your filter file was changed outside this app, so new prices wait.' : 'The filter in your game stays as it is until you press Save.'}`] = [x + 20, y + 90, 200, 20]
        if (bar) w[`bar: ${bar}`] = [x + 20, y + 90, 200, 20]
      }
      if (menu) { a.menu = [x + 200, y + 100, 200, 100]; for (const i of menu.rows) a[i] = [x + 205, y + 105 + i * 25, 190, 22] }
    }
    if (card) {
      w[`card: ${card}`] = [300, 300, 90, 20]; w[`card says: ${says() === 'Hidden' ? 'Hidden' : 'Shows'}`] = [300, 330, 90, 20]; w[`card keys: ${says() === 'Hidden' ? 'Hide' : says()}${own === null ? ', By price' : ''}`] = [300, 340, 90, 20]
      w[`card why: ${area < 60 && how !== 'one-level' ? 'The levelling rules show it: rare.' : 'Its score is 12.'}`] = [300, 350, 90, 20]
      for (const k of [0, 1, 2, 3, 4, 5, 9]) a[`key-${k}`] = [300 + k * 25, 400, 22, 22]
      Object.assign(a, { undo: [300, 440, 40, 20], save: [360, 440, 40, 20], go: [420, 300, 40, 20], 'card-right': [300 + wide, tall() ? 270 : 300, 6, tall() ? 260 : 200] }); if (tall()) a['banner-save'] = [500, 280, 40, 16]
    }
    if (note && !app.front) { w[note.text] = [400, 700, 200, 16]; a['button undo'] = [620, 700, 40, 16] }
    where(a, w)
    boxes = a
  }
  let boxes = {}
  const on = (name, x, y) => { const b = boxes[name]; return !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3] }
  function clicked (x, y) {
    if (note && on('button undo', x, y)) { if (how !== 'dead-undo') { set.strictAuto.paused = true; toLevel(note.was, true) } note = null; return }
    if (card) {
      const k = [0, 1, 2, 3, 4, 5, 9].find(k => on(`key-${k}`, x, y))
      if (k !== undefined) key(k)
      else if (on('undo', x, y)) { own = back.pop() ?? null; build() }
      else if (on('save', x, y)) { if (own !== null) items[card] = own; own = null; save(); card = null; up = open } else if (on('go', x, y)) { card = null; open = true }
      return
    }
    if (!open) return
    if (menu) {
      const i = menu.rows.find(i => on(String(i), x, y)), was = menu
      menu = null
      if (was.kind === 'window' && i === 2) { box = [...(how === 'jumps' ? [0, 0] : box.slice(0, 2)), ...FIRST.slice(2)]; keepBox() }
      if (was.kind === 'before' && i === 1) { const b = read(path.join(before, `poe${game}`, '1.filter')); if (how !== 'not-back') fs.writeFileSync(file, b); delete set.wrote; keep() }
      return
    }
    if (page && on('help-close', x, y)) { page = how === 'stays'; return }
    if (on('small', x, y)) { small = !small; return }
    if (on('how', x, y) && how !== 'dead') { page = true; return }
    if (on('close', x, y)) { open = page = false; up = !!card; return }
    if (steps) { if (on('later', x, y)) { steps = false } if (on('done', x, y)) { steps = false; told = true; reload() } return }
    if (on('ladder', x, y)) { set.by.level = Math.floor((x - boxes.ladder[0]) / 30); dirty = true } else if (on('save', x, y)) save()
    else if (on('reload', x, y)) reload()
    else if (on('before', x, y)) menu = { kind: 'before', rows: [1] }
    else if (y < box[1] + 40 && x < box[0] + 700) { if (last && Date.now() - last < 400) { small = !small; last = null } else last = Date.now() }
  }
  const keepBox = () => { if (how !== 'forgets') fs.writeFileSync(placeFile, JSON.stringify(box)) }
  function key (k) { if (how === 'keys-leak') gets(String(k)); if (how === 'dead-keys') return; back.push(own); own = k === 9 ? (delete items[card], null) : k; build() }
  function dragged (x, y, dx, dy) {
    if (card && on('card-right', x, y)) { wide += how === 'narrow' ? 0 : dx; return }
    if (!open || small) return
    const [l, t, w, h] = box, L = x < l + 6, R = x > l + w - 7, T = y < t + 5, B = y > t + h - 7
    if (!(L || R || T || B)) { if (y < t + 40) box = [l + dx, t + dy, w, h] } else {
      if (L) box = [l + dx, box[1], w - dx, box[3]]; else if (R) box[2] = w + dx
      if (T) box = [box[0], t + dy, box[2], h - dy]; else if (B) box[3] = h + dy
      if (how === 'both-sides' && L) box[2] += dx
    }
    keepBox()
  }
  const app = {
    overlay: true, front: true,
    heard (what, rest) {
      const n = rest.split(' ').map(Number)
      if (what === 'item') item = read(rest)?.toString()
      if (what === 'click') clicked(...n)
      if (what === 'drag') dragged(n[0], n[1], n[2] - n[0], n[3] - n[1])
      if (what === 'right' && open && n[1] < box[1] + 40) menu = { kind: 'window', rows: [0, 1, 2] }
      if (what === 'move') { hover = !up && n[0] >= 40 && n[0] < 80 && n[1] >= 1000 && n[1] < 1040; if (hover && how === 'lost-key') held = closed }
      if (what === 'key') {
        if (held === rest) { held = null; return }
        if (!app.front && (rest === 'Shift+Space' || rest === 'Escape')) closed = rest
        if (rest === 'Alt+Shift+F' && app.front) { open = up = true; app.front = false; if (how === 'key-leaks') gets('F') }
        if (rest === 'Alt+F') {
          if (card) { if (how !== 'silent') say('Click into the game first, hover the item, then press Alt + F.') } else { gets('Ctrl+C'); if (how === 'copies-twice') gets('Ctrl+C'); card = item.split(/\r?\n/)[2]; up = true; app.front = false; own = null; built = items[card] ?? 4; back = [] }
        }
        if (rest === 'Shift+Space') { app.front = !app.front; up = !app.front }
        if (rest === 'Escape') { card = null; menu = null; up = false; app.front = true }
        if (card && /^\d$/.test(rest)) key(Number(rest))
        if (rest === 'Alt+L') reload()
        const by = { 'Alt+]': 1, 'Alt+[': -1 }[rest]
        if (by) { say(`Loot filter: ${LEVELS[set.by.level + by]} · auto strictness paused`); toLevel(set.by.level + by) }
      }
      if (what === 'click' && !open && !card && !note) up = false
      tell()
    },
    picture: () => (page && how !== 'blank' ? [200, 180, 90] : open ? [60, 50, 40] : [10, 10, 10])
  }
  if (!filter) throw new Error('no filter tool in the settings')
  say(`filters where ${how === 'elsewhere' ? path.join(process.env.WOKE_TEST_HOME, '../../..', 'Path of Exile') : how === 'other-folder' ? path.join(process.env.WOKE_TEST_HOME, 'Other') : folder}`)
  // New prices, a moment after the start.
  if (web && set.savedLevel !== undefined) setTimeout(() => { if (ours() ? how !== 'no-prices' : how === 'over-others') write() }, 300)
  if (how === 'writes-at-start') setTimeout(() => write(), 200)
  setInterval(() => {
    const said = fs.readFileSync(client, 'utf8').slice(read2)
    read2 += said.length
    for (const l of said.split('\r\n')) {
      const to = /Generating level (\d+) area "(\w+)"/.exec(l)
      if (!to) continue
      town = /town/i.test(to[2])
      if (!town) area = Number(to[1])
      const go = () => {
        if (!set.strictAuto.on || set.strictAuto.paused || set.savedLevel === undefined || area < 80 || set.by.level === 4) return
        const was = set.by.level
        toLevel(4, true)
        note = { text: `Loot filter: Very strict, for area level ${area} maps. Press Alt + L to use it.`, was }
        say(note.text)
        if (how === 'auto-types') gets(LINE)
        tell()
      }
      clearTimeout(auto)
      if (town || how === 'mid-map') auto = setTimeout(go, 300)
    }
  }, 40)
  return app
}
