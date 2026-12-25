// A made-up Ctrl + Space search for the parts of parts/ctrl-space.mjs: a box with rows, kinds and a side, what
// was opened from it kept, and a price check that opens and can be pinned. `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'

const own = path.join(process.env.WOKE_NATIVE_KEPT, 'recent.json')
const inside = ([x, y], b) => x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]
const THINGS = [['Divine Orb', 'Currency'], ['Exalted Orb', 'Currency'], ['Orb of Annulment', 'Currency'], ['Headhunter', 'Leather Belt'], ['Andvarius', 'Gold Ring'], ['Orb size', 'Setting']]
const BOX = [100, 20, 520, 330]

export default ({ how, say, gets }) => {
  let front = true, open = false, text = '', all = false, clicked = false, lit = 0, kind = false, check = null, copied = false, places = {}
  let recent = fs.existsSync(own) && how !== 'forgets' ? JSON.parse(fs.readFileSync(own, 'utf8')) : []
  const keep = () => fs.writeFileSync(own, JSON.stringify(recent))
  function rows () {
    const q = text.toLowerCase()
    // What was typed is above the item opened from it, with the same words.
    if (!q) return THINGS.filter(t => recent.includes(t[0])).flatMap(t => [[t[0], 'Search again', `q:${t[0]}`], t])
    if (q === '12 * 12') return [[how === 'bad-sum' ? '12 * 12 = 145' : '12 * 12 = 144', 'Sum']]
    if (q === '2 div in chaos') return [[how === 'no-amount' ? '2 Divine Orbs' : '2 Divine Orbs = 390 chaos', 'Amount']]
    const found = THINGS.filter(t => t[0].toLowerCase().includes(q.replace(/s$/, '')))
    return kind && how !== 'dead-kinds' ? found.filter(t => t[1] === 'Setting') : found
  }
  function draw () {
    const areas = {}, words = {}, twice = []
    if (check && !(open && how !== 'both-seen')) areas.close = [60, 300, 20, 20]
    if (open) {
      areas['search-box'] = BOX
      areas.words = [130, 25, 400, 20]
      if (text) words[text] = [130, 25, 200, 20]
      areas['chip All'] = [110, 48, 40, 14]
      areas['chip Settings'] = [160, 48, 40, 14]
      if (!text) words.Recent = [110, 64, 100, 8]
      rows().forEach(([name, sub, id = name], i) => {
        const y = 80 + i * 44
        areas[`row ${id}`] = [102, y, 280, 40]
        twice.push([name, [140, y + 2, 200, 16]])
        words[`${sub} `.padEnd(i + sub.length + 1)] = [140, y + 22, 200, 14]
      })
      const on = rows()[lit]
      if (on) { areas.title = [400, 60, 200, 30]; words[`About ${on[0]}`] = [410, 65, 180, 20] }
    }
    places = areas
    say(`overlay where ${JSON.stringify({ areas: Object.entries(areas), words: [...twice, ...Object.entries(words)] })}`)
  }
  const shut = () => { open = false; front = true }
  function show (typed) {
    open = true; front = false; lit = 0; kind = false; all = false
    if (how !== 'keeps-words' || typed) text = typed
    if (check && !check.pinned) check = null
    const slow = how === 'slow' ? 240 : 14
    setTimeout(() => say(`search: first drawn after ${slow}.0 ms`), 20)
  }
  function key (k) {
    if (k === 'Shift+Space') { front = !front; if (front) open = false; return }
    if (k === 'Ctrl+Space') { if (open) { if (how !== 'key-stuck') shut() } else if (front) show(''); return }
    if (open) {
      if (k === 'Escape') { if (how === 'stuck') return; shut(); if (how === 'keeps-keys') front = false } else if (k === 'Ctrl+A') all = true
      else if (k === 'Down' && how !== 'dead-arrows') lit++
      else if (k === 'Up') lit--
      else if (k === 'Ctrl+Right') kind = true
      else if (k === 'Ctrl+Left') kind = false
      else if (k === 'Delete' && !text) { if (how !== 'no-delete') recent = recent.filter(r => r !== rows()[lit]?.[0]); keep() } else if (k === 'Enter' && rows()[lit]) { recent.unshift(rows()[lit][0]); keep(); shut(); check = {}; front = false }
      return
    }
    if (k === 'Ctrl+D' && copied) check = {}
    else if (k === 'Ctrl+P' && check) check.pinned = !check.pinned && how !== 'no-pin'
    else if (k === 'Escape') { if (!check?.pinned) check = null; front = true } else if (front) gets(k)
  }
  const app = {
    overlay: true,
    get front () { return front },
    set front (v) { front = v },
    heard (what, rest) {
      if (what === 'key') key(rest)
      if (what === 'item') copied = true
      if (what === 'type') {
        if (!open && !front) show(how === 'loses-letters' ? rest.slice(1) : rest)
        else if (open) { text = all ? rest : clicked && how === 'to-the-front' ? rest + text : text + rest; all = clicked = false; lit = 0; if (how === 'leaks') gets(rest) } else gets(rest)
      }
      if (what === 'click') {
        const at = rest.split(' ').map(Number), i = rows().findIndex(r => open && inside(at, places[`row ${r[2] ?? r[0]}`] ?? [0, 0, 0, 0]))
        if (i >= 0 && how !== 'dead-clicks') { clicked = true; if (rows()[i][2]) text = rows()[i][0]; else lit = i }
      }
      setImmediate(draw)
    },
    picture: () => [10, 10, 10 + lit * 60]
  }
  setTimeout(draw, 50)
  return app
}
