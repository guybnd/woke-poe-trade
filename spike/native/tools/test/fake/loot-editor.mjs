// A made-up filter editor for parts/loot-editor.mjs: its pages, its search, its undo and its notes on the dock.
// `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'

const kept = process.env.WOKE_NATIVE_KEPT, web = process.env.WOKE_SAVED_WEB
const LEVELS = ['Soft', 'Regular', 'Semi-strict', 'Strict', 'Very strict', 'Uber strict', 'Uber plus'], ORB = 'Orb of Annulment'
const read = f => { try { return JSON.parse(fs.readFileSync(f, 'utf8')) } catch { return null } }, copy = v => JSON.parse(JSON.stringify(v))
const BOX = [100, 40, 1000, 800]

export default ({ game, how, say, where, gets }) => {
  const folder = path.join(process.env.WOKE_TEST_HOME, 'Documents/My Games', game === 2 ? 'Path of Exile 2' : 'Path of Exile'), dir = path.join(kept, 'loot', `poe${game}`), f = path.join(dir, 'settings.json')
  const config = read(path.join(kept, 'apt-data/config.json')), build = config.widgets.some(w => w.wmType === 'woke-pob-builds' && fs.existsSync(path.join(w.buildsDir, w.activeBuild)))
  const priced = fs.existsSync(path.join(web, game === 2 ? 'poe2-ninja/Currency.json' : 'native/overviews.json'))
  const NEW = { presets: { currency: { items: {}, cats: {} } }, rules: [], edits: [], by: { level: 1 }, profiles: [{ id: 1, name: 'Loot filter' }], activeProfile: 1 }
  const old = read(f), c = old ?? NEW, mine = () => copy([c.presets, c.rules, c.edits])
  const others = c.others ?? {}
  let h = read(path.join(dir, 'history.json')) ?? { at: 0, steps: [] }, last = mine(), toast = null, saved = c.last ?? null, dirty = saved && JSON.stringify(saved.part) !== JSON.stringify(mine())
  let open = false, up = false, tab = 'Loot', page = 'Currency', from = [], menu = null, help = false, steps = false, naming = false, share = null, find = null, hit = 0, box = null, card = null, bySec = false, look = false, focus = null, folds = true, hover = false, clip = null, code = null
  const name = () => c.profiles.find(p => p.id === c.activeProfile).name, file = () => path.join(folder, `${name()} (woke).filter`)
  const keep = () => { if (how === 'not-kept') return; fs.mkdirSync(dir, { recursive: true }); fs.writeFileSync(f, JSON.stringify({ ...c, last: saved, others })); fs.writeFileSync(path.join(dir, c.activeProfile > 1 ? `history-${c.activeProfile}.json` : 'history.json'), JSON.stringify(h)) }
  const put = part => { [c.presets, c.rules, c.edits] = copy(part) }
  function did () { h.steps.length = h.at; h.steps.push({ before: last }); h.at++; last = mine(); dirty = true; toast = null; keep() }
  function undo () { if (!h.at) return; const now = mine(); put(h.steps[--h.at].before); h.steps[h.at].after = now; last = mine(); if (how === 'undo-takes-level') c.by.level = 1; dirty = true; keep() }
  function redo () { if (h.at >= h.steps.length || how === 'no-redo') return; put(h.steps[h.at++].after); last = mine(); keep() }
  const text = () => `# WOKE-LOOT-FILTER-EDITOR\n# woke-poe-trade's own loot filter, ${LEVELS[c.by.level]}, with 0 changes.\n${c.rules.map(r => `Show\n\tClass == ${r.of.map(x => `"${x}"`).join(' ')}\n`).join('')}${'Show\n'.repeat(3100)}Show # $type->woke->rest $tier->unknown\n\tSetBackgroundColor 100 0 100 255\n`
  function save (quiet) {
    const isNew = !fs.existsSync(file())
    fs.writeFileSync(file(), text())
    Object.assign(c, { savedLevel: c.by.level, savedDefaultsSig: 'now', savedPricesAt: Date.now() })
    saved = { part: mine(), level: c.by.level }; dirty = false; keep()
    if (isNew) steps = true; else if (!quiet) { gets(`Enter paste[/itemfilter ${name()} (woke)] Enter`); }
  }
  const cycle = () => { const e = c.presets.currency.items[ORB] ??= {}; e.mode = { hidden: 'always', always: undefined }[e.mode ?? ''] ?? (e.mode === 'always' ? undefined : 'hidden'); if (!e.mode) delete e.mode; if (!Object.keys(e).length) delete c.presets.currency.items[ORB]; did() }
  const mult = () => c.presets.currency.items[ORB]?.mult ?? 1
  const hits = () => (find === null || find.length < 2 ? [] : ['orb of alchemy', 'orb of annulment'].filter(n => n.includes(find.toLowerCase())))

  let a = {}
  const on = (n, x, y) => { const b = a[n]; return !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3] }
  function tell () {
    where({ 'icon loot-filter': [40, 1000, 40, 40], ...(hover ? { 'card loot-filter': [40, 850, 300, 140] } : {}) }, {}, 'dock')
    a = {}
    const w = {}, [x, y] = BOX
    if (!up) return where({ })
    if (hover) {
      w[LEVELS[c.by.level]] = [50, 860, 60, 16]
      const notes = []
      if (dirty && old && c.savedDefaultsSig !== 'now') { notes.push('An update changed your filter. Save your changes to put it in game.'); a.save = [50, 950, 60, 20] }
      const days = Math.floor((Date.now() - c.savedPricesAt) / 86400000)
      if (!priced) notes.push(how === 'no-word' ? 'Nothing' : 'No poe.ninja prices for this league yet, so the safety net is empty.')
      else if (days >= 3 && how !== 'no-old') { notes.push(`Your filter's prices are ${days} days old. Rebuild it with today's prices?`); a.rebuild = [120, 950, 60, 20] }
      if (how !== 'no-note') notes.forEach((n, i) => { w[n] = [50, 880 + i * 20, 200, 16] })
    }
    a.grip = [5, 5, 20, 20]
    if (open) {
      Object.assign(a, { 'loot-filter': BOX,  close: [x + 970, y + 5, 20, 20], how: [x + 900, y + 5, 20, 20], profile: [x + 800, y + 5, 80, 20], find: [x + 300, y + 40, 200, 20], History: [x + 600, y + 40, 60, 20], Gear: [x + 520, y + 40, 60, 20], save: [x + 900, y + 770, 60, 20] })
      if (h.at) a.undo = [x + 600, y + 770, 60, 20]
      if (dirty) a.changes = [x + 20, y + 770, 60, 20]
      if (dirty && saved) a.discard = [x + 700, y + 770, 60, 20]
      if (toast) a['toast-undo'] = [x + 500, y + 740, 40, 20]
      if (tab === 'History') Object.assign(a, { history: [x + 10, y + 70, 900, 600], redo: [x + 60, y + 100, 40, 20] })
      if (tab === 'Gear') {
        a['gear-rail'] = [x + 10, y + 70, 100, 300]; a['Base ranks'] = [x + 15, y + 80, 90, 20]
        if (page === 'Base ranks') { a.ranks = [x + 120, y + 70, 700, 500]; if (build && !c.presets.ranks) a['off-build'] = [x + 700, y + 80, 100, 20] }
      }
      if (tab !== 'Loot') a['Your rules'] = [x + 680, y + 40, 60, 20]
      if (tab === 'Loot') {
        a.ladder = [x + 20, y + 40, 210, 20]
        a.rail = [x + 10, y + 70, 100, 600]; ['Your rules', 'Always on', 'Currency', 'Gold'].forEach((n, i) => { a[n] = [x + 15, y + 80 + i * 30, 90, 20] })
        if (page === 'Gold') a['gold-steps'] = [x + 120, y + 70, 200, 20]
        if (page === 'Your rules') {
          Object.assign(a, { rules: [x + 120, y + 70, 400, 600], new: [x + 440, y + 80, 60, 20], builder: [x + 530, y + 70, 400, 600] })
          c.rules.forEach((r, i) => { w[`rule ${r.of.length && how !== 'struck' ? 'fine' : 'struck'}: ${r.name}`] = [x + 130, y + 110 + i * 30, 300, 20] })
          if (c.rules.length) a.adder = [x + 540, y + 100, 200, 20]
        }
        if (page === 'Currency') {
          a['head-orbs'] = [x + 120, y + 110, 800, 24]
          if (card || !folds) for (const n of [card ?? ORB]) { a[`row-${n}`] = [x + 120, y + 140, 800, 20]; a.state = [x + 130, y + 142, 16, 16] }
          if (card) {
            a[`card-body-${card}`] = [x + 120, y + 170, 800, 300]; a.sec = [x + 130, y + 180, 50, 16]; a.item = [x + 200, y + 180, 50, 16]; a.look = [x + 260, y + 200, 20, 20]
            w[`verdict: Shows · ${mult() > 1.4 && how !== 'same-step' ? 'Big' : 'Decent'}`] = [x + 300, y + 180, 80, 16]
            if (look) a['Sound-on'] = [x + 130, y + 400, 20, 16]; else a.track = [x + 130, y + 240, 500, 18]
          }
        }
      }
      if (find !== null && find.length > 1 && focus === 'find') { a.found = [x + 300, y + 62, 400, 200]; hits().forEach((_, i) => { a[i] = [x + 305, y + 65 + i * 24, 390, 20] }) }
      if (help) Object.assign(a, { 'filter-help': [x + 10, y + 40, 980, 700], 'show-0': [x + 20, y + 200, 60, 20] })
      if (menu) { a.menu = [x + 780, y + 30, 200, 260]; for (const i of menu) a[i] = [x + 785, y + 35 + i * 26, 190, 22]; w[`Share “${name()}”…`] = a[5]; w['Import a shared filter…'] = a[6] }
      if (naming) a.go = [x + 700, y + 5, 40, 20]
      if (steps) Object.assign(a, { 'new-file': [x + 200, y + 300, 300, 150], done: [x + 400, y + 420, 60, 20], later: [x + 320, y + 420, 60, 20] })
      if (share) { a['share-box'] = [x + 300, y + 40, 500, 150]; a['share-close'] = [x + 780, y + 45, 16, 16]; if (share === 'out') a.copy = [x + 310, y + 100, 60, 20]; else a.read = [x + 600, y + 70, 40, 20]; if (code) a.into = [x + 400, y + 130, 60, 20] }
    }
    where(a, w)
  }
  const go = to => { from.push(page); page = to; card = null }
  function to (id) {
    const all = c.activeProfile
    others[all] = { part: mine(), level: c.by.level, saved, h }
    c.activeProfile = id
    const o = others[id]
    if (o) { if (how !== 'one-profile') put(o.part); c.by.level = o.level; saved = o.saved; h = o.h } else h = { at: 0, steps: [] }
    last = mine(); save(true)
  }
  function clicked (x, y) {
    if (on('icon loot-filter', x, y)) return
    if (hover) { if (on('save', x, y)) save(); if (on('rebuild', x, y)) open = true; hover = false; return }
    if (!open) return
    focus = null
    if (steps) { if (on('done', x, y) || on('later', x, y)) { steps = false; if (on('done', x, y)) gets(`Enter paste[/itemfilter ${name()} (woke)] Enter`) } return }
    if (help) { if (on('show-0', x, y)) { help = how === 'help-stays'; tab = 'Loot' } return }
    if (menu) {
      const i = menu.find(i => on(String(i), x, y)); menu = null
      if (i === 3) naming = true; else if (i === 5) share = 'out'; else if (i === 6) { share = 'in'; code = null; clip = null } else if (i === 0) to(1)
      return
    }
    if (naming && on('go', x, y)) { naming = false; c.profiles.push({ id: 2, name: `Copy of ${name()}` }); to(2); return }
    if (share) {
      if (on('share-close', x, y)) share = null
      else if (on('copy', x, y)) board = copy(mine())
      else if (on('read', x, y) && clip) { code = clip; if (how === 'read-changes') { put(clip); did() } } else if (on('into', x, y)) { if (how !== 'not-in') put(code); share = code = null; did() }
      return
    }
    if (on('toast-undo', x, y)) { note(); return }
    if (on('close', x, y)) { open = false; up = false; app.front = false; return }
    if (on('how', x, y)) { help = true; return }
    if (on('ladder', x, y)) { c.by.level = Math.floor((x - a.ladder[0]) / 30); dirty = true; focus = 'ladder'; keep(); return }
    if (on('find', x, y)) { focus = 'find'; find ??= ''; return }
    if (on('profile', x, y)) { menu = c.profiles.length > 1 ? [0, 1, 3, 4, 5, 6, 7, 8] : [0, 2, 3, 4, 5, 6, 7]; return }
    if (on('undo', x, y) && y > 700) { undo(); return }
    if (on('discard', x, y)) { toast = { part: mine(), level: c.by.level }; const t = toast; put(saved.part); c.by.level = saved.level; did(); dirty = false; toast = t; return }
    if (on('save', x, y)) { save(); return }
    if (on('History', x, y)) { tab = 'History'; return }
    if (on('redo', x, y)) { redo(); return }
    if (tab !== 'Loot' && on('Your rules', x, y)) { tab = 'Loot'; return }
    if (on('Gear', x, y)) { tab = 'Gear'; return }
    if (on('Base ranks', x, y)) { page = 'Base ranks'; return }
    if (on('off-build', x, y)) { if (how !== 'dead-build') c.presets.ranks = { 'Rusted Sword': 'never' }; did(); return }
    for (const n of ['Your rules', 'Always on', 'Currency', 'Gold']) if (tab === 'Loot' && on(n, x, y)) { go(n); focus = 'rail'; return }
    if (on('new', x, y)) { c.rules.unshift({ id: c.rules.length + 1, name: 'New rule', of: [] }); did(); return }
    if (on('adder', x, y)) { focus = 'adder'; box = ''; return }
    if (on('state', x, y)) { cycle(); return }
    if (on('sec', x, y)) { bySec = true; return }
    if (on('item', x, y)) { bySec = false; return }
    if (on('look', x, y)) { look = !look; return }
    if (on('Sound-on', x, y)) { if (bySec) c.presets.currency.cats.orbs = { sound: null }; else c.presets.currency.items[ORB] = { look: 1 }; did(); return }
    if (on('head-orbs', x, y)) { if (card) card = null; if (how !== 'no-fold' || folds) folds = !folds }
  }
  let board = null
  function note () { const t = toast; put(t.part); if (how !== 'level-stays') c.by.level = t.level; did(); toast = null }
  const pick = i => { const n = hits()[i]; if (!n) return; tab = 'Loot'; page = 'Currency'; card = n.replace(/\b(orb|a\w+)/g, m => m[0].toUpperCase() + m.slice(1)); look = bySec = false; find = null; focus = null }
  function key (k) {
    if (how === 'keys-leak' && /^(Down|Ctrl\+[YZ])$/.test(k)) gets(k)
    if (k === 'Ctrl+A' && focus === 'find') { find = ''; hit = 0 }
    if (focus === 'find' && k === 'Down' && how !== 'no-down') hit = (hit + 1) % Math.max(1, hits().length)
    if (focus === 'find' && k === 'Up' && how !== 'no-down') hit = (hit + 1) % Math.max(1, hits().length)
    if (focus === 'ladder' && (k === 'Right' || k === 'Left')) { c.by.level += k === 'Right' ? 1 : -1; keep() }
    if (k === 'Tab' && focus === 'rail') focus = 'next'
    else if (k === 'Enter' && focus === 'next') go('Gold')
    else if (k === 'Enter' && focus === 'find') pick(hit)
    else if (k === 'Enter' && focus === 'adder' && box) { c.rules[0].of.push(box); box = ''; focus = null; did() }
    if (k === 'Ctrl+V' && share === 'in') clip = board
    if (k === 'Ctrl+Z') { if (how === 'dock-dead' && grabbed) return; if (toast && how !== 'steps-back') note(); else undo() }
    if (k === 'Ctrl+Y') redo()
    if (k === 'Ctrl+S' && how !== 'no-save-key') save()
  }
  let grabbed = false
  const app = {
    overlay: true, front: true,
    heard (what, rest) {
      const n = rest.split(' ').map(Number)
      if (what === 'type') { if (focus === 'find') { find += rest; hit = 0 } else if (focus === 'adder') box += rest }
      if (what === 'move') { hover = up && on2([40, 1000, 40, 40], n) }
      if (what === 'click') { grabbed = on2([5, 5, 20, 20], n); if (!grabbed) clicked(...n) }
      if (what === 'back') { page = how === 'no-back' ? page : from.pop() ?? page; card = null }
      if (what === 'drag' && on('track', n[0], n[1])) { c.presets.currency.items[ORB] = { mult: 1 + (n[2] - n[0]) / 200 }; did() }
      if (what === 'key') {
        if (rest === 'Alt+Shift+F') { open = up = true; app.front = false } else if (rest === 'Shift+Space') { app.front = !app.front; up = !app.front; if (!up) hover = false } else if (rest === 'Escape') { if (menu) menu = null; else { up = false; hover = false; focus = null; app.front = true } } else if (open && up) key(rest)
      }
      tell()
    },
    picture: () => [60, 50, 40]
  }
  const on2 = (b, [x, y]) => x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]
  say(`filters where ${folder}`)
  tell()
  return app
}
