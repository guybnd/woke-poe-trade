// A made-up Campaign guide, Run timer and Labyrinth for the parts of parts/campaign.mjs that don't ask the tools'
// page. They go by the game's log, as the real ones do. `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'

const kept = process.env.WOKE_NATIVE_KEPT, ACTS = { 1: 10, 2: 6 }
const inside = ([x, y], b) => !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]
const two = v => String(v).padStart(2, '0'), clock = ms => `${Math.floor(ms / 60000)}:${two(Math.floor(ms / 1000) % 60)}`

export default ({ game, how, say, where, gets }) => {
  const client = path.join(kept, `Client${game}.txt`), file = path.join(kept, 'apt-data/config.json')
  const config = JSON.parse(fs.readFileSync(file, 'utf8')), tool = type => config.widgets.find(w => w.wmType === type)
  const timer = game === 2 ? tool('woke-run-timer').poe2 : tool('woke-run-timer')
  const save = () => { if (how !== 'not-saved') fs.writeFileSync(file, JSON.stringify(config)) }
  let read = fs.statSync(client).size, zone = '', area = '', level = null, front = true, mouse = [5, 5], hover = null, held = null, menu = null, pin = null, step = 4, turned = 0
  let run = null, window = null, tab = 'Splits', past = null, quits = false, removed = null, rows = null, typed = '', asked = false, been = false, places = {}
  const on = name => inside(mouse, places[name])
  const elapsed = () => (run.since ? run.ms + Date.now() - run.since : run.ms)
  const begin = () => { run = { ms: 0, since: Date.now() } }
  const pause = () => { if (run && how !== 'no-pause') run = run.since ? { ms: how === 'pause-runs' ? 0 : elapsed(), since: how === 'pause-runs' ? run.since : null, paused: true } : { ms: run.ms, since: Date.now() } }
  const labs = () => /Labyrinth/.test(area) || (how === 'lab-stays' && been)
  const icons = () => [...(zone && level && !labs() && !/Hideout/.test(area) ? ['campaign'] : []), ...(game === 1 && labs() ? ['lab'] : [])]
  const icon = id => [900 + icons().indexOf(id) * 50, 1300, 40, 40]
  const box = () => [900, 850, 400, 430]
  function draw () {
    const dock = {}, seen = {}, words = {}, open = held ?? hover
    const guide = ([x, y], buttons) => {
      words[zone] = [x + 10, y + 5, 150, 20]
      for (let i = 0; i < 3; i++) seen[`step-${step + i}`] = [x + 10, y + 60 + i * 30, 300, 20]
      if (run) { seen['run-times'] = [x + 10, y + 200, 90, 20]; words[clock(elapsed())] = [x + 40, y + 200, 50, 20]; if (!run.since || run.paused) seen.paused = [x + 200, y + 200, 20, 20] }
      if (buttons) { seen.back = [x + 10, y + 300, 24, 24]; seen.on = [x + 40, y + 300, 24, 24] }
    }
    for (const i of icons()) dock[`icon ${i}`] = icon(i)
    if (icons().includes('campaign')) { words[`Lv ${level} ±0`] = [1000, 1290, 60, 16]; if (run) words[how === 'clock-stands' ? '0:01' : clock(elapsed())] = [1000, 1310, 50, 16] }
    if (open && icons().includes(open)) {
      const b = dock[`card ${open}`] = box()
      if (open === 'campaign') guide(b, held === 'campaign')
      else {
        if (/Airlock/.test(area)) for (let i = 0; i < 4; i++) seen[`lab-${i}`] = [b[0] + 10 + i * 60, b[1] + 30, 50, 20]
        else words[how === 'wrong-lab' ? 'Uber Labyrinth' : 'Merciless Labyrinth'] = [b[0] + 10, b[1] + 5, 150, 20]
        seen.again = [b[0] + 100, b[1] + 100, 80, 20]
      }
    }
    if (menu) { const b = dock[`menu ${menu}`] = [900, 1100, 200, 180]; seen['pin-card'] = [b[0], b[1], 200, 30] }
    if (pin) { const b = dock['pin campaign'] = [1700, 300, 300, 400], was = zone; if (how === 'pin-old') zone = pin; guide(b, false); zone = was; seen['pin-close'] = [b[0] + 270, b[1], 26, 26] }
    if (window) {
      const [x, y] = seen[window] = [200, 100, 500, 600]
      seen.close = [x + 470, y + 5, 22, 22]
      if (window === 'woke-lab') {
        ['normal', 'cruel', 'merciless', ...(how === 'three-labs' ? [] : ['uber'])].forEach((l, i) => { seen[l] = [x + 5, y + 50 + i * 40, 190, 30] })
        if (asked) { seen.again = [x + 250, y + 50, 80, 24]; seen.page = [x + 350, y + 50, 24, 24] }
      } else {
        if (run) { seen.pause = [x + 400, y + 5, 20, 20]; seen.end = [x + 430, y + 5, 20, 20] } else seen.start = [x + 400, y + 5, 20, 20]
        ;['Splits', ...(run ? ['Timeline'] : []), 'Past runs'].forEach((t, i) => { seen[`tab-${t}`] = [x + 10 + i * 100, y + 40, 80, 24] })
        const line = i => [x + 5, y + 110 + i * 30, 480, 26]
        if (tab !== 'Past runs') { seen.town = [x + 60, y + 75, 100, 20] }
        if (tab === 'Splits') { seen.total = [x + 10, y + 100, 90, 24]; words[clock(run ? elapsed() : 0)] = [x + 10, y + 100, 90, 24]; for (let i = 0; i < ACTS[game]; i++) seen[`act-${i}`] = line(i + 1) }
        if (tab === 'Timeline') seen.view = [x + 300, y + 100, 90, 24]
        if (tab === 'Past runs' && past) seen.back = [x + 10, y + 570, 50, 20]
        else if (tab === 'Past runs') {
          const done = timer.history.filter(r => r.finished), early = timer.history.filter(r => !r.finished)
          done.forEach((r, i) => { seen[`run-${r.id}`] = line(i); if ((game === 1 || r.startedAt >= 1_797_015_600_000) && r.charName === (how === 'wrong-best' ? 'SlowerRun' : 'BestRun')) seen.best = [x + 200, y + 115 + i * 30, 16, 16] })
          seen.quits = line(done.length)
          if (quits) early.forEach((r, i) => { seen[`run-${r.id}`] = line(done.length + 1 + i) })
        }
        if (rows) words.Remove = [x + 550, y + 200, 90, 24]
        if (removed) seen['note-undo'] = [x + 100, y + 650, 60, 24]
      }
    }
    places = { ...dock, ...seen, ...words }
    where(dock, words, 'dock'); where(seen, words)
  }
  const drop = id => { removed = [timer.history.findIndex(r => r.id === id), timer.history.find(r => r.id === id)]; timer.history = timer.history.filter(r => r.id !== id); save() }
  function inWindow () {
    const now = Object.entries(places).find(([n, b]) => /^run-\d+$/.test(n) && inside(mouse, b))?.[0]
    if (on('close')) { if (how !== 'stays-open') window = null } else if (window === 'woke-lab') {
      if (on('page')) { if (how !== 'no-page') say('not opened, this start calls no real site: https://www.poelab.com/') } else if (['normal', 'cruel', 'merciless', 'uber'].some(on)) asked = true
    } else if (on('start')) begin()
    else if (on('end')) { if (how === 'keeps-short') timer.history.push({ id: 1, charName: '', finished: false }); run = null; save() } else if (on('town')) { timer.skipTown = !timer.skipTown; save() } else if (on('back')) past = null
    else if (on('quits')) quits = !quits
    else if (now) past = now
    else for (const t of ['Splits', 'Timeline', 'Past runs']) if (on(`tab-${t}`)) tab = t
  }
  function click () {
    if (rows && on('Remove')) { drop(rows); rows = null } else if (removed && on('note-undo')) { if (how !== 'no-undo') timer.history.splice(removed[0], 0, removed[1]); removed = null; save() } else if (menu && on('pin-card')) { pin = zone; menu = null } else if (pin && on('pin-close')) pin = null
    else if (window && on(window)) inWindow()
    else if (held && on('on')) step += how === 'two-steps' ? 2 : 1
    else if (held && on('back')) step--
    else { const id = icons().find(i => inside(mouse, icon(i))); if (id) held = held === id ? null : id; else if (front) gets('click') }
  }
  const NAMES = { 'run timer': 'woke-run-timer', labyrinth: 'woke-lab' }
  const app = {
    get front () { return front },
    set front (v) { front = v; if (how === 'timer-sleeps' && run) run = v ? { ms: elapsed(), since: null } : { ms: run.ms, since: run.since ?? Date.now() }; setImmediate(draw) },
    heard (what, rest) {
      const n = rest.split(' ').map(Number)
      if (['move', 'click', 'right'].includes(what)) {
        mouse = n
        hover = icons().find(i => inside(mouse, icon(i))) ?? (hover && inside(mouse, box()) ? hover : null)
        if (menu && !hover && !inside(mouse, places[`menu ${menu}`])) menu = null
      }
      if (what === 'click') click()
      if (what === 'right') { if (hover) menu = hover; else rows = +(Object.entries(places).find(([k, b]) => /^run-\d+$/.test(k) && inside(mouse, b))?.[0].slice(4) ?? 0) || null }
      // One step in 120 ms, as the real one.
      if (what === 'wheel' && hover === 'campaign' && Date.now() - turned >= 120) { turned = Date.now(); step += n[0] < 0 ? 1 : -1; if (how === 'wheel-leaks') gets('wheel') }
      if (what === 'type') typed = rest
      if (what === 'key' && rest === 'Enter' && NAMES[typed]) { window = NAMES[typed]; typed = '' }
      if (what === 'key' && front && /^Ctrl\+Alt\+[OIUZ]$/.test(rest)) {
        say(`hotkey ${rest.replaceAll('+', ' + ')}`)
        const k = rest.at(-1)
        if (how === 'key-leaks') gets(rest)
        if (k === 'O' && how !== 'key-dead') step++
        if (k === 'I') step--
        if (k === 'U') pause()
        if (k === 'Z') { window = 'woke-run-timer'; tab = how === 'wrong-tab' ? 'Past runs' : 'Splits'; front = false }
      }
      setImmediate(draw)
      if (what === 'enter' || what === 'leave') return 'true'
    }
  }
  setInterval(() => {
    const now = fs.readFileSync(client, 'utf8'), said = now.slice(read)
    read = now.length
    for (const l of said.split('\r\n')) {
      const to = /Generating level \d+ area "(\w+)"/.exec(l)
      if (to) { area = to[1]; been ||= /Labyrinth/.test(area); if (/^(1_1_1|G1_1)$/.test(area) && !run) begin() }
      const name = /You have entered (.*)\.$|Set Source \[(.*)\]$/.exec(l)
      if (name) zone = how === 'old-zone' ? 'Somewhere' : name[1] ?? name[2]
      const up = /is now level (\d+)/.exec(l)
      if (up) level = +up[1]
    }
    draw()
  }, 100)
  setTimeout(draw, 50)
  return app
}
