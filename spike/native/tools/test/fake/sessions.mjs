// A made-up Sessions for the parts of parts/sessions.mjs: its window, icon and card. It goes by the game's log and
// writes the files, as the real one does. `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'
import { SESSIONS, files } from '../parts/sessions.mjs'

const kept = process.env.WOKE_NATIVE_KEPT
const inside = ([x, y], b) => !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]
const read = f => JSON.parse(fs.readFileSync(f, 'utf8'))
const clock = ms => `${Math.floor(ms / 60_000)}:${String(Math.floor(ms / 1000) % 60).padStart(2, '0')}`
const day = ms => new Date(ms).setHours(0, 0, 0, 0)

export default ({ game, how, say, where, gets }) => {
  const f = files(kept, game), client = path.join(kept, `Client${game}.txt`)
  let maps = read(f.recent), died = read(f.deaths), farm = read(f.old)
  if (how === 'loses-old') maps = maps.slice(0, 1)
  let at = fs.statSync(client).size, live = [], front = true, mouse = [5, 5], hover = false, menu = false, window = false, tab = 'Map history', typed = '', note = null, lines = null, fate = null, scroll = 0, opened = new Set([day(maps[0].enteredAt)]), one = false, typing = false, text = '', places = {}
  const on = name => inside(mouse, places[name])
  const ICON = [900, 1300, 40, 40], CARD = [900, 900, 400, 390], W = [200, 100, 600, 700], LIST = [210, 300, 580, 440]
  function draw () {
    const dock = {}, seen = {}, words = []
    const says = (t, b) => words.push([t, b])
    if (live.length) dock['icon session-analytics'] = ICON
    if (live.length && hover) { dock['card session-analytics'] = CARD; says('This session', [905, 905, 90, 20]); says(`1m · ${live.length === 1 || how === 'one-map' ? '1 map' : `${live.length} maps`}`, [1100, 905, 90, 20]) }
    if (menu) { dock['menu session-analytics'] = [900, 1100, 200, 180]; says('All play sessions', [905, 1105, 120, 24]) }
    if (window) {
      const [x, y] = seen[SESSIONS] = W
      seen.close = [x + 570, y + 5, 22, 22]
      ;['Map history', 'Play sessions', 'Sessions', 'Maps'].forEach((t, i) => { seen[`tab-${t}`] = [x + 10 + i * 130, y + 150, 110, 24] })
      if (tab === 'Map history') {
        seen.history = LIST
        let top = LIST[1] + 30 - scroll
        const put = (name, h, said) => { if (top + h > LIST[1] && top < LIST[1] + LIST[3]) { seen[name] = [LIST[0], top, LIST[2], h]; said?.forEach((t, i) => says(t, [LIST[0] + 5 + i * 140, top + 4, 100, 18])) } top += h }
        for (const d of [...new Set(maps.map(m => day(m.enteredAt)))].sort((a, b) => b - a)) {
          const of = maps.filter(m => day(m.enteredAt) === d)
          put(`day-${d}`, 32, ['Yesterday', `${of.length} maps`])
          if (opened.has(d)) for (const m of of) { put(`map-${m.enteredAt}`, 28, ['09:05', m.name, 'T16', clock(m.mapMs)]); if (fate === m.enteredAt) put('fate', 60, how === 'no-death' ? ['Mods'] : ['1st death', '09:07']) }
        }
      }
      if (tab === 'Play sessions') { seen.nights = LIST; if (live.length) says('This session', [LIST[0] + 5, LIST[1] + 5, 100, 18]); says('Session of Thu 24 Dec', [LIST[0] + 5, LIST[1] + 50, 140, 18]); says('1h · 2 maps', [LIST[0] + 300, LIST[1] + 50, 90, 18]) }
      if (tab === 'Sessions' && !one) { seen['old-sessions'] = LIST; if (farm) { seen['row-0'] = [LIST[0], LIST[1] + 5, 580, 28]; says(farm.strategy, [LIST[0] + 120, LIST[1] + 8, 80, 20]) } }
      if (tab === 'Sessions' && one) {
        seen['run-0'] = [LIST[0], LIST[1] + 40, 580, 70]; seen['took-0'] = [LIST[0] + 30, LIST[1] + 60, 300, 4]; seen['loot-0-0'] = [LIST[0] + 30, LIST[1] + 75, 160, 20]; seen.remove = [LIST[0] + 480, LIST[1] + 410, 80, 24]
        if (typing) seen['my-price'] = [LIST[0] + 120, LIST[1] + 76, 60, 18]
      }
      if (note) seen['note-undo'] = [x + 100, y + 660, 60, 24]
      lines?.forEach((l, i) => says(l, [x + 100, y + 400 + i * 30, 150, 24]))
    }
    places = { ...dock, ...seen, ...Object.fromEntries(words) }
    where(dock, words.filter(w => w[1][0] >= 900), 'dock'); where(seen, words.filter(w => w[1][0] < 900))
  }
  const save = () => { if (farm) fs.writeFileSync(f.old, JSON.stringify(farm)); else fs.rmSync(f.old, { force: true }) }
  const drop = () => farm.runs[0].loot[0], run = () => farm.runs[0]
  const undo = (does, back) => { does(); save(); note = () => { if (how !== 'no-undo') back(); save() } }
  function pick (l) {
    lines = null
    if (l === 'Set my price…') { typing = true; text = '' }
    if (l === "Back to poe.ninja's price") { drop().chaos = drop().read; delete drop().read; save() }
    if (l === 'Leave out') undo(() => { run().excluded = true }, () => { run().excluded = false })
  }
  function enter () { typing = false; if (how !== 'forgets-read') drop().read ??= drop().chaos; drop().chaos = +text; save() }
  function inWindow () {
    if (on('close')) { window = false; one = false } else if (on('row-0')) one = true
    else if (on('remove')) { const was = farm; undo(() => { farm = null; one = false }, () => { farm = was }) } else for (const t of ['Map history', 'Play sessions', 'Sessions']) if (on(`tab-${t}`)) { tab = t; one = false }
    if (tab !== 'Map history' || !on('history')) return
    const d = Object.keys(places).find(n => n.startsWith('day-') && on(n)), m = Object.keys(places).find(n => n.startsWith('map-') && on(n))
    if (d) { const n = +d.slice(4); if (!opened.delete(n)) opened.add(n) }
    if (m) fate = fate === +m.slice(4) ? null : +m.slice(4)
  }
  function click () {
    const l = lines?.find(on)
    if (l) pick(l); else if (menu && on('All play sessions')) { menu = false; window = true; tab = 'Play sessions' } else if (note && on('note-undo')) { note(); note = null } else if (window && inside(mouse, W)) { lines = null; inWindow() } else if (front) gets('click')
  }
  function right () {
    if (inside(mouse, ICON) && live.length) { menu = true; hover = false } else if (window && on('loot-0-0')) lines = [drop().read === undefined ? 'Set my price…' : 'Change my price…', ...(drop().read === undefined ? [] : ["Back to poe.ninja's price"]), 'Leave out']; else if (window && on('run-0')) lines = ['Leave out']
  }
  const app = {
    get front () { return front },
    set front (v) { front = v; setImmediate(draw) },
    heard (what, rest) {
      const n = rest.split(' ').map(Number)
      if (['move', 'click', 'right'].includes(what)) {
        mouse = n
        hover = live.length > 0 && !menu && (inside(mouse, ICON) || (hover && inside(mouse, CARD)))
        if (menu && !inside(mouse, places['menu session-analytics'])) menu = false
        if (how === 'card-leaks' && hover) gets('move')
      }
      if (what === 'click') click()
      if (what === 'right') right()
      if (what === 'wheel' && window && on('history')) scroll = Math.max(0, Math.min(scroll - n[0] / 2, Math.max(0, 62 + maps.length * 28 - LIST[3])))
      if (what === 'type') { if (typing) text += rest; else typed = rest }
      if (what === 'key' && rest === 'Enter') { if (typing) enter(); else if (typed === 'sessions') { window = true; typed = '' } }
      if (what === 'key' && rest === 'Escape') { if (lines) lines = null; else if (typing) { if (how === 'escape-keeps') enter(); typing = false } }
      setImmediate(draw)
      if (what === 'enter' || what === 'leave') return 'true'
    }
  }
  setInterval(() => {
    const now = fs.readFileSync(client, 'utf8'), said = now.slice(at)
    at = now.length
    for (const l of said.split('\r\n')) {
      const to = /Generating level (\d+) area "(\w+)" with seed (\d+)/.exec(l), name = /(?:You have entered|Set Source \[)\s*([^.\]]+)/.exec(l), last = live.at(-1)
      if (to) { if (last && how !== 'unsaved') { maps.unshift(last); if (how === 'twice') maps.unshift(last); fs.writeFileSync(f.recent, JSON.stringify(maps)); opened.add(day(last.enteredAt)) } live.push({ key: `${to[2]}:${to[3]}`, name: '', areaLevel: +to[1], enteredAt: Date.now(), mapMs: 1000, deaths: 0 }) }
      if (name && live.length) live.at(-1).name = name[1]
      if (/has been slain/.test(l) && last) { last.deaths++; if (how !== 'no-record') died.deaths.push({ id: `d${Date.now()}`, at: Date.now(), areaId: last.key.split(':')[0] }); fs.writeFileSync(f.deaths, JSON.stringify(died)) }
    }
    if (said) draw()
  }, 60)
  setTimeout(draw, 50)
  return app
}
