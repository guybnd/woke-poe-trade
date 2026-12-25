// A made-up Atlas strategies for the parts of parts/atlas.mjs: its window with the tree and the loadout, the import,
// the question about unsaved changes, its icon and card. `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'
import { ATLAS, LIB, idsOf, linkOf } from '../parts/atlas.mjs'

const kept = process.env.WOKE_NATIVE_KEPT
const inside = ([x, y], b) => !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]
const W = [100, 100, 1500, 800], TREE = [460, 160, 700, 720], SIDE = [1160, 130, 440, 760], ICON = [900, 1300, 40, 40], CARD = [900, 900, 400, 390], MENU = [900, 1100, 260, 190]
const TYPES = ['Abyss', 'Beyond', 'Breach', 'Delirium', 'Essence', 'Harvest', 'Ritual', 'Blight']

export default ({ game, how, say, gets }) => {
  const file = path.join(kept, 'apt-data/config.json'), client = path.join(kept, `Client${game}.txt`), config = JSON.parse(fs.readFileSync(file, 'utf8'))
  const tool = config.widgets.find(w => w.wmType === ATLAS), search = config.widgets.find(w => w.wmType === LIB).entries[0]
  const save = () => fs.writeFileSync(file, JSON.stringify(config))
  let front = true, mouse = [5, 5], open = false, typed = '', clip = '', field = '', box = false, bad = false, asks = null, picks = null, gone = null, home = false, tools = false, card = false, menu = false, back = [], again = [], all = [], dock = []
  let read = fs.existsSync(client) ? fs.statSync(client).size : 0
  const put = (n, b, to = all) => to.push([n, b]), on = n => [...all, ...dock].some(a => a[0] === n && inside(mouse, a[1]))
  const now = () => tool.strategies.find(s => s.id === tool.selectedId)
  const link = () => tool.drafts?.[tool.selectedId] ?? now().treeUrl
  const draft = to => { if (to === now().treeUrl) delete tool.drafts?.[tool.selectedId]; else (tool.drafts ??= {})[tool.selectedId] = to; save() }
  const dirty = () => !!tool.drafts?.[tool.selectedId]
  /** Every passive of the plan has its place on a grid. */
  const at = i => [TREE[0] + 300 + (i % 8) * 48, TREE[1] + 110 + Math.floor(i / 8) * 90, 44, 60]
  const over = () => { const ids = idsOf(now().treeUrl), i = ids.findIndex((_, i) => inside(mouse, at(i))); return i < 0 ? null : { id: ids[i], at: at(i) } }

  function draw () {
    all = []; dock = []
    const words = []
    if (home && how !== 'no-icon') put('icon atlas', ICON, dock)
    if (home && card) {
      put('card atlas', CARD, dock); put('thread-0', [905, 905, 300, 26], dock); put('cost-0', [905, 940, 300, 22], dock); put('copy-0', [1250, 1000, 20, 20], dock)
      if (how !== 'no-device') put('device', [905, 970, 300, 20], dock)
    }
    if (home && menu) { put('menu atlas', MENU, dock); put('own-0', [905, 1105, 250, 24], dock) }
    if (!front) { put('all-tools', [10, 200, 40, 40]); if (tools) put('popup', [60, 200, 400, 600]) }
    if (open) {
      put(ATLAS, W); put('close', [1570, 105, 20, 20]); put('import', [380, 105, 20, 20]); put('loadout', SIDE); put('tree-toggle', [1500, 135, 20, 20])
      put(`tool-${tool.wmId}`, [10, 400, 40, 40])
      tool.strategies.forEach((s, i) => {
        const b = [104, 300 + i * 50, 340, 46]
        put(`saved-${s.id}`, b); if (inside(mouse, b)) put('remove', [400, b[1] + 10, 20, 20])
      })
      if (box) { put('import-box', [104, 130, 340, 160]); put('import-text', [108, 134, 330, 80]); put('import-go', [380, 250, 60, 24]); if (bad) put('import-bad', [108, 275, 300, 14]) }
      if (gone) put('note-undo', [300, 860, 80, 24])
      words.push([now().name, [1170, 135, 200, 20]])
      now().threads.forEach((t, i) => {
        const y = 200 + i * 40
        put(`slot-${i}`, [1170, y, 420, 34]); put('type', [1172, y + 2, 30, 30]); put('fewer', [1400, y + 6, 20, 20]); put('more', [1440, y + 6, 20, 20]); put('drop', [1560, y + 6, 20, 20])
      })
      put('add-thread', [1170, 500, 420, 30])
      if (picks != null) TYPES.forEach((_, i) => put(`pick-type-${i}`, [1170 + i * 50, 550, 46, 50]))
      if (!tool.treeHidden) {
        put('tree-map', TREE); put('tree-fit', [1100, 135, 20, 20]); put('tree-close', [1130, 135, 20, 20])
        if (dirty()) { put('unsaved', [470, 165, 300, 34]); put('tree-save', [560, 170, 60, 22]) }
        const n = over()
        if (n) put(`tree-node-${n.id}`, n.at)
      }
      if (asks) { put('unsaved-question', [600, 400, 400, 160]); put('ask-keep', [620, 520, 90, 24]); put('ask-drop', [720, 520, 130, 24]); put('ask-save', [860, 520, 120, 24]) }
    }
    say(`dock where ${JSON.stringify({ areas: dock, words: [] })}`)
    say(`overlay where ${JSON.stringify({ areas: all, words })}`)
  }
  function shut () { open = false; asks = null }
  function ask (kind) { if (dirty() && how !== 'never-asks') asks = kind; else done(kind) }
  function done (kind) { asks = null; if (kind === 'window') shut(); else { tool.treeHidden = true; save() } }
  function comes () {
    bad = false
    if (!field.startsWith('woke-atlas:')) { bad = how !== 'says-nothing'; return }
    const id = Math.max(...tool.strategies.map(s => s.id)) + 1, s = JSON.parse(Buffer.from(field.slice(11), 'base64').toString()).strategies[0]
    tool.strategies.push({ ...s, id, ...(how === 'no-threads' ? { threads: [] } : {}) }); tool.selectedId = id; box = false; save()
  }
  function click () {
    const t = now().threads
    if (asks) {
      if (on('ask-keep')) asks = null
      else if (on('ask-drop')) { if (how === 'drops') draft(now().treeUrl); done(asks) } else if (on('ask-save')) { if (how !== 'not-saved') { now().treeUrl = link(); draft(now().treeUrl) } done(asks) }
      return
    }
    if (on('all-tools')) { tools = true; return }
    if (!open) {
      if (on('copy-0')) clip = search.text
      else if (on('own-0')) { menu = false; for (const g of ['Ctrl+F', `paste[${search.text}]`, 'Enter']) gets(g); if (how === 'twice') gets(`paste[${search.text}]`) } else if (on('icon atlas')) { card = menu = false; open = true; front = false } else if (front) gets('click')
      return
    }
    const slot = t.findIndex((_, i) => on(`slot-${i}`)), type = TYPES.findIndex((_, i) => on(`pick-type-${i}`)), row = tool.strategies.find(s => on(`saved-${s.id}`))
    if (on('close')) ask('window')
    else if (on(`tool-${tool.wmId}`)) { if (how === 'icon-shuts') shut(); else ask('window') } else if (on('tree-close')) ask('tree')
    else if (on('tree-toggle')) { tool.treeHidden = false; save() } else if (on('import')) box = true
    else if (on('import-go')) comes()
    else if (on('tree-save')) { if (how !== 'not-saved') { now().treeUrl = link(); draft(now().treeUrl) } } else if (on('remove')) { gone = { i: tool.strategies.indexOf(row), row }; tool.strategies.splice(gone.i, 1); tool.selectedId = 1; save() } else if (on('note-undo')) { if (how !== 'no-undo') tool.strategies.splice(gone.i, 0, gone.row); gone = null; save() } else if (row) { tool.selectedId = row.id; save() } else if (type >= 0) { t[picks].type = TYPES[type]; picks = null; save() } else if (on('add-thread')) { t.push({ type: 'Abyss', count: 1 }); save() } else if (slot >= 0) {
      if (on('type')) picks = slot
      else if (on('more')) t[slot].count++
      else if (on('fewer')) t[slot].count--
      else if (on('drop')) t.splice(slot, 1)
      if (how !== 'not-kept') save()
    } else if (!tool.treeHidden && over()) {
      const i = idsOf(link()).indexOf(over().id)
      if (i > 0 && how !== 'no-refund') { back.push(link()); again = []; draft(linkOf(idsOf(link()).slice(0, i))) }
    }
  }
  const app = {
    get front () { return front },
    set front (v) { front = v; asks = null; if (v) { app.was = open; open = false } else open = !!app.was; setImmediate(draw) },
    picture: () => (open && !tool.treeHidden && how !== 'dark' ? [120, 100, 60] : [10, 10, 10]),
    heard (what, rest) {
      let told = ''
      if (['move', 'click', 'right'].includes(what)) {
        mouse = rest.split(' ').map(Number)
        if (!open) card = home && !menu && (inside(mouse, ICON) || (card && inside(mouse, CARD)))
        if (how === 'card-leaks' && card) gets('move')
      }
      if (what === 'click') click()
      if (what === 'right' && on('icon atlas')) { card = false; menu = true }
      if (what === 'type') typed = rest
      if (what === 'clip') { if (rest) { clip = rest; told = 'true' } else told = clip }
      if (what === 'key') {
        if (rest === 'Enter' && typed === 'atlas strategies') { open = true; tools = false; typed = '' }
        if (rest === 'Ctrl+V') field = clip
        if (rest === 'Ctrl+Z' && back.length) { again.push(link()); draft(back.pop()) }
        if (rest === 'Ctrl+Y' && again.length && how !== 'no-redo') { back.push(link()); draft(again.pop()) }
      }
      setImmediate(draw)
      return what === 'enter' || what === 'leave' ? 'true' : told
    }
  }
  setInterval(() => {
    const size = fs.existsSync(client) ? fs.statSync(client).size : 0
    if (size === read) return
    const said = fs.readFileSync(client, 'utf8').slice(read); read = size
    for (const m of said.matchAll(/area "([^"]+)"/g)) home = m[1].startsWith('Hideout') || how === 'icon-stays'
    draw()
  }, 100).unref()
  setTimeout(draw, 50)
  return app
}
