// A made-up Jewel searcher and Watcher's Eye finder for the parts of parts/jewel-windows.mjs. `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'

const kept = process.env.WOKE_NATIVE_KEPT, JEWELS = 'woke-megalo', EYE = 'woke-watchers-eye'
const inside = ([x, y], b) => x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]
const SEEDS = { 'Lethal Pride': [11, 22, 33, 44, 55, 66], 'Brutal Restraint': [510, 520, 530, 540, 550, 560] }
const MODS = ['Cold Damage', 'Critical Strike Chance', 'Cold Penetration'].map(m => `#% increased ${m} while affected by Hatred`)

export default ({ game, how, say }) => {
  const file = path.join(kept, 'apt-data/config.json'), c = JSON.parse(fs.readFileSync(file, 'utf8'))
  const jewels = c.widgets.find(w => w.wmType === JEWELS), eye = c.widgets.find(w => w.wmType === EYE)
  const save = () => { if (how !== 'unsaved') fs.writeFileSync(file, JSON.stringify(c)) }
  const mine = () => { const m = ((jewels.rare ??= {})[`poe${game}`]) ??= {}; m.tags ??= []; m.picks ??= {}; return m }
  if (how === 'forgets') { jewels.tab = 'megalo'; jewels.edits = {}; if (jewels.timeless) jewels.timeless = null; if (eye) eye.auras = [] }
  jewels.timeless ??= { jewel: 'Lethal Pride', wants: {} }
  let front = true, mouse = [5, 5], opened = null, picker = false, typed = '', field = null, menu = null, tags = false, check = false, klass = null, tip = null
  let areas = [], words = [], y = 0
  const put = (name, said, x = 100, w = 200) => { areas.push([name, [x, y, w, 12]]); if (said) words.push([said, [x + 2, y + 1, w - 4, 10]]); y += 14 }
  const line = said => { words.push([said, [320, y + 1, 150, 10]]); y += 14 }
  const on = name => areas.some(a => a[0] === name && inside(mouse, a[1])), onWord = w => words.some(a => a[0] === w && inside(mouse, a[1]))
  const fits = (name, what) => how === 'no-find' || field !== what || name.toLowerCase().includes(typed.toLowerCase())
  function draw () {
    areas = []; words = []; y = 30
    if (!front) { put('all-tools', null, 5, 20); if (picker) put('popup', null, 30, 60) }
    if (check) put('league', 'league Standard', 600, 40)
    if (opened) {
      const top = y
      put('close', null, 500, 20)
      if (opened === JEWELS) drawJewels(); else drawEye()
      if (menu === 'saved') { put('saved-list'); put('save-set'); for (const s of saved()) put(`saved-${s.name}`) }
      if (tip && how !== 'no-tip') line(tip)
      areas.push([opened, [90, top, 480, y - top + 5]])
    }
    say(`overlay where ${JSON.stringify({ areas, words })}`)
  }
  const saved = () => (opened === EYE ? eye.saved : Object.values(jewels.rare.saved ?? {}).flat())
  function drawJewels () {
    for (const t of ['Megalomaniac', 'Rare jewels', ...(game === 1 ? ['Forbidden Flame and Flesh', 'Timeless'] : ['Pale Sovereign'])]) put(`tab-${t}`, t)
    if (jewels.tab === 'megalo') {
      put('add-tags')
      if (tags) { put('tag-browser'); put('find-tag'); for (const t of ['Fire', 'Physical']) if (fits(t, 'find-tag')) put(`add-${t}`) }
      if (jewels.edits.add) { put('group-Physical'); put('tick-Physical') }
      line('Weight')
    }
    if (jewels.tab === 'rare') { put('tag-Attack'); put('saved'); put('clear-picks'); if (mine().tags.includes('Attack')) for (const m of 'abcde') put(`tick-${m}`) }
    if (jewels.tab === 'forbidden') {
      put('source'); if (menu === 'source') line('Pick a class')
      if (jewels.picked) { put('class'); if (menu === 'class') line('Ranger') }
      if (klass) for (let i = 0; i < 6; i++) { put(`pair-N${i}`); put(`Forbidden Flame-N${i}`) }
    }
    if (jewels.tab === 'pale') { put('tag-Attack'); put('tag-Physical'); put('find-affinity'); if (jewels.paleTag) for (const m of ['Crushing', 'Boast', 'Skulking']) if (fits(m, 'find-affinity')) put(`M-${m}`) }
    if (jewels.tab === 'timeless') {
      const t = jewels.timeless
      put('ring'); put('jewel'); if (menu === 'jewel') for (const j of Object.keys(SEEDS)) line(j)
      put('add-stat'); if (field === 'add-stat') put('options')
      if (t.wants[t.jewel]?.length && how !== 'no-seeds') for (const n of SEEDS[how === 'same-seeds' ? 'Lethal Pride' : t.jewel]) put(`seed-${n}`)
    }
  }
  function drawEye () {
    put('add-open'); if (menu === 'auras') { put('add-list'); for (const a of ['Grace', 'Hatred']) if (fits(a, 'aura')) put(`add-${a}`) }
    put('saved')
    if (eye.auras.includes('Hatred')) { put('group-Hatred'); for (const m of MODS) { put(`mod-${m}`, null, 100, 100); put(`line-${m}`); if (eye.picks.some(p => p.id === m)) put(`least-${m}-box`) } }
    if (eye.picks.length) { put('clear-picks'); put('search') }
  }
  const copy = v => JSON.parse(JSON.stringify(v))
  function click () {
    if (front) return
    if (on('all-tools')) { picker = true; typed = ''; return }
    if (on('close')) { opened = null; return }
    const was = menu, close = () => { menu = null; field = null }
    const opens = name => { menu = was === name ? null : name; typed = '' }
    if (on('save-set')) { const s = opened === EYE ? { name: typed, auras: eye.auras, picks: copy(eye.picks) } : { name: typed, picks: copy(mine().picks) }; if (opened === EYE) eye.saved.push(s); else ((jewels.rare.saved ??= {})[`poe${game}`] ??= []).push(s); close(); return save() }
    for (const s of was === 'saved' ? saved() : []) if (on(`saved-${s.name}`)) { if (how !== 'no-load') { if (opened === EYE) eye.picks = copy(s.picks); else mine().picks = copy(s.picks) } close(); return save() }
    if (on('saved')) { field = 'name'; return opens('saved') }
    if (on('clear-picks')) { if (opened === EYE) eye.picks = []; else mine().picks = {}; return save() }
    if (opened === JEWELS) {
      const t = jewels.timeless
      for (const [name, id] of [['Megalomaniac', 'megalo'], ['Rare jewels', 'rare'], ['Forbidden Flame and Flesh', 'forbidden'], ['Pale Sovereign', 'pale'], ['Timeless', 'timeless']]) if (on(`tab-${name}`)) { jewels.tab = id; close(); return save() }
      if (on('add-tags')) { tags = !tags; return }
      for (const f of ['find-tag', 'find-affinity', 'add-stat']) if (on(f)) { field = f; typed = ''; return }
      if (on('add-Physical')) { jewels.edits = { add: ['Physical'] }; return save() }
      if (on('tick-Physical')) { jewels.picks = { x: 1 }; return save() }
      if (onWord('Weight')) { jewels.mode = 'weight'; return save() }
      if (jewels.tab === 'pale' && on('tag-Attack')) { jewels.paleTag = true; return }
      if (on('tag-Attack')) { mine().tags = ['Attack']; return save() }
      if (on('tick-a')) { mine().picks = { a: { on: true, must: how !== 'no-must' && !!mine().picks.a } }; return save() }
      if (on('source')) return opens('source')
      if (onWord('Pick a class')) { jewels.picked = true; return close() }
      if (on('class')) return opens('class')
      if (onWord('Ranger')) { klass = 'Ranger'; return close() }
      if (on('Forbidden Flame-N0')) { check = how !== 'no-check'; return }
      if (on('M-Crushing')) { jewels.pale = { picks: ['Moderate|Crushing'] }; return save() }
      if (on('jewel')) return opens('jewel')
      for (const j of Object.keys(SEEDS)) if (was === 'jewel' && onWord(j)) { t.jewel = j; close(); return save() }
      return
    }
    if (on('add-open')) { field = 'aura'; return opens('auras') }
    if (on('search')) { check = how !== 'no-check'; return }
    for (const m of MODS) {
      if (on(`least-${m}-box`)) { field = `least ${m}`; typed = ''; return }
      if (on(`mod-${m}`)) { eye.picks = [{ id: m }]; return save() }
    }
  }
  const app = {
    get front () { return front },
    set front (to) { front = to; picker = false; if (to) { opened = null; check = false; menu = null } setImmediate(draw) },
    heard (what, rest) {
      if (what === 'move' || what === 'click') mouse = rest.split(' ').map(Number)
      draw()
      if (what === 'move') tip = on('Forbidden Flame-N0') ? 'Forbidden Flame' : on(`line-${MODS[0]}`) ? "Watcher's Eye · Hatred" : null
      if (what === 'click') click()
      if (what === 'type') typed += rest
      if (what === 'key') {
        if (rest === 'Ctrl+A') typed = ''
        if (rest === 'Escape') { if (menu || field) { if (how === 'escape-shuts') opened = null; menu = null; field = null } else if (check) check = false; else app.front = true }
        if (rest === 'Enter') {
          if (picker) { picker = false; opened = typed === 'jewel searcher' ? JEWELS : EYE; typed = '' } else if (field === 'add-stat') { jewels.timeless.wants[jewels.timeless.jewel] = [{ key: typed }]; save() } else if (field === 'aura') { eye.auras = ['Hatred']; typed = ''; save() } else if (field?.startsWith('least ')) { eye.picks[0].min = Number(typed) > 25 ? Number(typed) : null; field = null; save() }
        }
      }
      setImmediate(draw)
    }
  }
  setTimeout(draw, 50)
  return app
}
