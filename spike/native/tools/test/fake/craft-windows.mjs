// A made-up Craft and Lab gems for the parts of parts/craft-windows.mjs: an item with steps, a list of bases, tiers,
// the pin, gems of each colour and the Labyrinth's card. `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'

const kept = process.env.WOKE_NATIVE_KEPT, CRAFT = 'woke-craft', GEMS = 'woke-lab-gems'
const inside = ([x, y], b) => !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]
const BOX = [100, 40, 480, 300], CARD = [420, 100, 200, 200], ICON = [300, 340, 16, 16]

export default ({ game, how, say, where, gets }) => {
  const client = path.join(kept, `Client${game}.txt`), file = path.join(kept, 'apt-data/config.json')
  const c = JSON.parse(fs.readFileSync(file, 'utf8')), craft = c.widgets.find(w => w.wmType === CRAFT), gems = c.widgets.find(w => w.wmType === GEMS)
  const save = () => { if (how !== 'unsaved') fs.writeFileSync(file, JSON.stringify(c)) }
  if (how === 'forgets') { craft.action = null; if (gems) gems.view = 'color' }
  let read = fs.statSync(client).size, lab = false, front = true, mouse = [5, 5], opened = null, check = false, picker = false, typed = '', held = false, copied = null, card = false, open = null, field = null, text = ''
  let steps = [], at = 0, base = null, tiers = false, menu = false, type = null, search = '', tip = false
  let areas = [], words = [], dock = {}
  const on = name => areas.some(a => a[0] === name && inside(mouse, a[1]))
  const put = (name, b, said) => { areas.push([name, b]); if (said) words.push([said, [b[0] + 2, b[1] + 1, Math.max(4, b[2] - 4), Math.max(4, b[3] - 2)]]) }
  const item = () => steps[at]
  const add = mods => { steps = [...steps.slice(0, at + 1), { ...item(), mods }]; at++ }
  function start (text) {
    const l = text.split(/\r?\n/)
    steps = [{ name: how === 'nameless' ? 'Nothing' : l.filter(Boolean)[2], mods: l.filter(x => /^[+\d].*\(/.test(x)).slice(0, 6) }]
    at = 0; opened = CRAFT
  }
  function draw () {
    areas = []; words = []; dock = {}
    if (lab) dock['icon lab'] = ICON
    if (card) { dock['card lab'] = CARD; if (how !== 'no-gems') ['Red', 'Green'].forEach((n, i) => put(`lab-top-${n}`, [CARD[0], CARD[1] + 20 + i * 20, 200, 18], `${n} gem`)) }
    if (!front) { put('all-tools', [5, 100, 20, 20]); if (picker) put('popup', [30, 100, 60, 100]) }
    if (check) put('craft', [10, 10, 20, 20])
    if (opened === CRAFT) drawCraft()
    if (opened === GEMS) drawGems()
    say(`overlay where ${JSON.stringify({ areas, words })}`)
    where(dock, {}, 'dock')
  }
  function drawCraft () {
    const [x, y] = BOX
    put(CRAFT, BOX); put('close', [x + 460, y + 2, 14, 14]); put('pin', [x + 440, y + 2, 14, 14])
    if (!item()) {
      put('craft-type', [x + 10, y + 30, 60, 14]); put('craft-base', [x + 80, y + 30, 60, 14]); put('quick-86', [x + 150, y + 30, 30, 14]); put('start', [x + 200, y + 30, 40, 14])
      if (type === null) return
      if (type === 'open') put('type-Ring', [x + 10, y + 50, 60, 14], 'Ring')
      if (type === 'Ring') ['Sapphire Ring', 'Ruby Ring'].filter(b => how === 'no-find' || b.toLowerCase().includes(typed)).forEach((b, i) => put(`base-${i}`, [x + 80, y + 50 + i * 16, 100, 14], b))
      return
    }
    put('card', [x + 40, y + 20, 200, 120]); put('item-name', [x + 45, y + 22, 180, 14], item().name)
    item().mods.forEach((m, i) => put(`mod-${i}`, [x + 45, y + 40 + i * 14, 190, 13], m))
    ;['undo', 'redo'].forEach((n, i) => put(n, [x + 40 + i * 20, y + 145, 14, 14]))
    steps.forEach((_, i) => { put(`step-${i}`, [x + 90 + i * 20, y + 145, 16, 14]); if (i === at) put('step-now', [x + 90 + i * 20, y + 145, 16, 14]) })
    put('orb-chaos', [x + 5, y + 20, 20, 20]); put('picked', [x + 40, y + 165, 200, 30]); if (craft.action) put('picked-name', [x + 45, y + 167, 100, 12], 'Chaos Orb')
    put('rarity-rare', [x + 40, y + 200, 40, 14]); put('rarity-magic', [x + 90, y + 200, 40, 14]); put('mod-search', [x + 260, y + 20, 100, 14]); put('prefixes', [x + 260, y + 40, 200, 200])
    ;['+(1-119) to maximum Life', '+(1-90) to maximum Mana'].filter(r => how === 'no-filter' || r.toLowerCase().includes(search)).forEach((r, i) => put('row', [x + 260, y + 45 + i * 80, 200, 14], r))
    if (tiers) for (let i = 0; i < 4; i++) put(`tier-life-${i + 1}`, [x + 260, y + 62 + i * 14, 200, 13])
    if (menu) put('Remove it', [x + 100, y + 220, 80, 14])
    const orb = [x + 5, y + 20, 20, 20]
    if (!front) tip = inside(mouse, orb) && how !== 'no-tip'; else if (how !== 'tip-stays') tip = how === 'tip-in-play' && inside(mouse, orb)
    if (tip) put('tip', [x + 30, y + 250, 100, 14], 'Chaos Orb')
  }
  function drawGems () {
    const [x, y] = BOX
    put(GEMS, BOX); put('close', [x + 460, y + 2, 14, 14]); put('skip-thin', [x + 400, y + 20, 14, 14]); put('tab-Specific gem', [x + 100, y + 20, 80, 14]); put('gem-state', [x + 5, y + 35, 60, 14])
    if (gems.view === 'specific') {
      put('min-profit', [x + 300, y + 40, 60, 14])
      if (field === null && gems.minProfit > 100 && how !== 'no-least') return
      for (let i = 0; i < 4; i++) put(`base-Gem ${i}`, [x + 5, y + 60 + i * 16, 400, 14], `Gem ${i}`)
      if (open) { put('versions', [x + 5, y + 130, 400, 40]); put('gem-One of them', [x + 5, y + 132, 400, 14], 'One of them') }
      return
    }
    ;['1', '20/20'].forEach((n, i) => put(`state-${n}`, [x + 5, y + 55 + i * 16, 400, 14], n))
    ;['Red', 'Green', 'Blue'].forEach((n, i) => { put(`pool-${n}`, [x + 5, y + 90 + i * 40, 400, 14]); put(`ev-${n}`, [x + 350, y + 90 + i * 40, 50, 14]); put(`gem-${n} gem`, [x + 5, y + 106 + i * 40, 400, 14], `${n} gem`); if (on(`gem-${n} gem`) && how !== 'no-tip') put('tip', [x + 5, y + 250, 100, 14], `${n} gem`) })
  }
  function click () {
    if (front) { if (check && on('craft')) { check = false; front = false; return start(copied) } if (how !== 'swallows' || !opened) gets('click'); if (how === 'catches' && on('rarity-magic')) add(['other']); return }
    if (on('all-tools')) { picker = true; typed = ''; return }
    if (on('close')) { opened = null; return }
    if (opened === GEMS) {
      if (on('skip-thin')) gems.skipThin = !gems.skipThin
      for (const s of ['1', '20/20']) if (on(`state-${s}`)) gems.gemState = s
      if (on('tab-Specific gem')) { gems.view = 'specific'; delete gems.x }
      if (on('min-profit')) { field = 'min'; text = '' }
      if (on('base-Gem 0')) open = true
      return save()
    }
    if (opened !== CRAFT) return
    if (on('pin')) { craft.pinned = !craft.pinned; craft.wmFlags = craft.pinned ? [] : ['hide-on-blur']; return save() }
    if (!item()) {
      if (on('craft-type')) type = 'open'; else if (on('type-Ring')) { type = 'Ring'; typed = '' } else if (on('base-0')) base = 'Sapphire Ring'; else if (on('start') && base) { steps = [{ name: base, mods: [] }]; at = 0 }
      return
    }
    if (on('orb-chaos')) { held = !held; craft.action = held ? 'chaos' : null; return save() }
    if (on('undo')) { at = Math.max(0, at - 1); if (how === 'undo-wrong') item().mods = ['wrong']; return }
    if (on('redo')) { at = Math.min(steps.length - 1, at + 1); return }
    if (menu && on('Remove it')) { menu = false; return how === 'no-remove' ? undefined : add([]) }
    if (on('rarity-rare')) return add([])
    if (on('mod-search')) { field = 'search'; search = ''; return }
    if (on('row')) { tiers = !tiers; return }
    if (on('tier-life-1')) return add(how === 'no-add' ? [] : ['+119 to maximum Life'])
    if (on('item-name') && held) add(how === 'same-mods' ? item().mods : item().mods.map((m, i) => `${m} ${steps.length}${i}`))
  }
  const app = {
    get front () { return front },
    set front (to) {
      front = to; if (to && how !== 'holds') held = false; picker = false; check = false
      if (to && opened && !(opened === CRAFT && craft.pinned && how !== 'pin-goes') && how !== 'stays') { opened = null; steps = opened ? steps : []; at = 0 }
      setImmediate(draw)
    },
    heard (what, rest) {
      if (['move', 'click', 'right'].includes(what)) { mouse = rest.split(' ').map(Number); card = lab && (inside(mouse, ICON) || (card && inside(mouse, CARD))) }
      if (what === 'click') { draw(); click() }
      if (what === 'right' && opened === CRAFT && on('mod-0')) menu = true
      if (what === 'item') copied = fs.readFileSync(rest, 'utf8')
      if (what === 'type') { if (picker || type === 'Ring') typed += rest; if (field === 'search') search += rest; if (field === 'min') text += rest }
      if (what === 'key') {
        if (rest === 'Ctrl+D') check = true
        if (rest === 'Alt+C') { front = false; if (how === 'old-item' && steps.length) opened = CRAFT; else start(copied) }
        if (rest === 'Enter' && picker) { picker = false; opened = typed === 'craft' ? CRAFT : GEMS; type = null; typed = '' } else if (rest === 'Enter' && field === 'min') { gems.minProfit = +text; field = null; save() }
        if (rest === 'Ctrl+A') text = ''
        if (rest === 'Ctrl+Z') at = Math.max(0, at - 1)
      }
      setImmediate(draw)
    },
    picture: () => (opened && how !== 'unseen' ? [90, 70, 40] : [10, 10, 10])
  }
  setInterval(() => {
    const now = fs.readFileSync(client, 'utf8'), said = now.slice(read)
    read = now.length
    if (!said) return
    lab = said.includes('Labyrinth_OH') ? how !== 'no-icon' : how === 'icon-stays' && lab
    draw()
  }, 40)
  setTimeout(draw, 50)
  return app
}
