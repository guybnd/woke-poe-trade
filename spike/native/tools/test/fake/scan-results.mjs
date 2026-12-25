// The made-up windows of the reads for the parts of parts/scan-results.mjs. It goes by the picture shown and writes the
// settings, as the real ones do. `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'
import { CORES, ESSENCE, READ, SCANS, SOLVER, WICKER } from '../parts/scan-results.mjs'

const inside = ([x, y], b) => !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]
const W = [200, 100, 900, 700], ICON = [900, 1300, 40, 40], CARD = [900, 900, 400, 390]
const VISCERA = ["Adherent's Crown", "Al-Hezmin's Head", "Ancestor's Club", 'Arachnid Egg Sac', 'Arachnid Fangs', 'Arachnid Leg', "Warden's Arm"]
const TYPED = { 'essence scan': ESSENCE, 'expedition solver': SOLVER, 'soul cores': CORES, wickerman: WICKER }

export default ({ game, how, say, where, gets }) => {
  const file = path.join(process.env.WOKE_NATIVE_KEPT, 'apt-data/config.json'), config = JSON.parse(fs.readFileSync(file, 'utf8'))
  const tool = t => config.widgets.find(w => w.wmType === t) ?? {}
  const save = () => fs.writeFileSync(file, JSON.stringify(config))
  let front = true, mouse = [5, 5], places = {}, window = null, typed = '', box = null, scans = false, list = [], opened = null, note = null, area = null, held = null
  // A scan that is on has its entry and its key, with no page: `Settings::add_scans`.
  const scan = SCANS[game], keyed = () => { const k = tool(scan.type)[scan.prop]; return !!k && !config.woke.off.includes(scan.module) && how !== 'dead-key' }
  function addScan () {
    if (how === 'no-entry' || config.woke.off.includes(scan.module) || tool(scan.type).wmType) return
    config.widgets.push({ wmId: 99, wmType: scan.type, wmFlags: [], carried: [], [scan.prop]: how === 'no-key' ? null : scan.key.replace('+', ' + ') }); save()
  }
  addScan()
  const on = name => inside(mouse, places[name])
  function draw () {
    const dock = {}, seen = {}, [x, y] = W
    if (scans) dock['icon essence-scan'] = ICON
    if (scans && front && inside(mouse, ICON)) { dock['card essence-scan'] = CARD; list.forEach((n, i) => { seen[`verdict-${n}`] = [CARD[0] + 10, CARD[1] + 50 + i * 30, 60, 20] }) }
    if (!front && window) {
      seen[window] = W
      const row = (name, i) => { seen[name] = [x + 10, y + 150 + i * 30, 300, 26] }
      if (window === ESSENCE) { list.forEach((n, i) => row(`verdict-${n}`, i)); if (list.length) seen.clear = [x + 800, y + 600, 20, 20] }
      if (window === SOLVER) {
        (tool(SOLVER).carried ?? []).forEach((n, i) => row(`rune-${n}`, i))
        Object.assign(seen, { watch: [x + 300, y + 50, 100, 30], clear: [x + 800, y + 100, 20, 20], 'scan-area': [x + 500, y + 5, 80, 20] })
      }
      if (window === CORES) {
        const gems = how === 'worst-first' ? ['Arc', 'Fireball'] : ['Fireball', 'Arc']
        gems.filter(g => !tool(CORES).paysOnly || g === 'Fireball' || how === 'pays-all').forEach((g, i) => row(`gem-${g}`, i * 4))
        if (opened === 'Fireball') { seen['support-Blind'] = [x + 20, y + 190, 100, 20]; seen['bad-rolls'] = [x + 20, y + 215, 100, 20] }
        Object.assign(seen, { 'pays-only': [x + 500, y + 50, 80, 24], 'core-Finesse': [x + 300, y + 50, 80, 24] })
      }
      if (window === WICKER) {
        VISCERA.filter(v => how === 'finds-all' || v.toLowerCase().includes(typed)).forEach((v, i) => row(`viscera-${v}`, i * 2))
        if (opened && how !== 'stays-shut') seen.act = [x + 20, y + 180, 60, 20]
        seen['box Filter by Viscera, boss, map or effect'] = [x + 20, y + 80, 700, 20]
      }
      if (note) seen['note-undo'] = [x + 100, y + 650, 60, 24]
    }
    if (!front && area) {
      seen['scan-area-box'] = area; seen['scan-area-corner'] = [area[0] + area[2] - 5, area[1] + area[3] - 5, 14, 14]
      ;['save', 'auto', 'cancel'].forEach((n, i) => { seen[`scan-area-${n}`] = [1300 + i * 100, 1200, 80, 24] })
    }
    places = { ...dock, ...seen }
    where(dock, {}, 'dock'); where(seen)
  }
  const undo = back => { note = how === 'no-undo' ? () => {} : back }
  const PLACE = () => { const a = tool(SOLVER).area; return a && how !== 'forgets-place' ? [a.x, a.y, a.width, a.height].map(v => Math.round(v * 1000)) : [300, 300, 500, 400] }
  function click () {
    if (area) {
      const [x, y, width, height] = area.map(v => v / 1000)
      if (on('scan-area-save')) { tool(SOLVER).area = { x, y, width, height }; area = null; save() } else if (on('scan-area-auto')) { tool(SOLVER).area = null; area = null; save() } else if (on('scan-area-cancel')) { if (how === 'cancel-saves') { tool(SOLVER).area = { x, y, width, height }; save() } area = null }
      return
    }
    if (note && on('note-undo')) { note(); note = null; return save() }
    if (!window || !inside(mouse, W)) return
    if (window === ESSENCE && on('clear')) { const had = list; list = []; undo(() => { list = had }) }
    if (window === SOLVER) {
      const t = tool(SOLVER), rune = t.carried.find(r => on(`rune-${r}`))
      if (rune) { t.carried = t.carried.filter(r => r !== rune); if (how !== 'not-saved') save() } else if (on('clear')) { const had = t.carried; t.carried = []; save(); undo(() => { t.carried = had }) } else if (on('scan-area')) area = PLACE()
    }
    if (window === CORES) {
      if (on('gem-Fireball')) opened = opened ? null : 'Fireball'
      if (on('pays-only')) { tool(CORES).paysOnly = true; save() }
      if (on('core-Finesse')) { tool(CORES).core = 'finesse'; save() }
    }
    if (window === WICKER) { box = on('box Filter by Viscera, boss, map or effect'); if (on(`viscera-${VISCERA[0]}`)) opened = opened ? null : VISCERA[0] }
  }
  const app = {
    get front () { return front },
    set front (v) { front = v; if (v && how !== 'box-stays') area = null; setImmediate(draw) },
    heard (what, rest) {
      const n = rest.split(' ').map(Number)
      if (['move', 'click', 'right'].includes(what)) mouse = n
      if (what === 'click') click()
      if (what === 'drag' && area) {
        mouse = n.slice(0, 2)
        const [dx, dy] = [n[2] - n[0], n[3] - n[1]]
        held = on('scan-area-corner') ? 'corner' : on('scan-area-box') ? 'box' : null
        if (held === 'corner' && how !== 'no-corner') area = [area[0], area[1], area[2] + dx, area[3] + dy]
        if (held === 'box') area = [area[0] + dx, area[1] + dy, area[2], area[3]]
      }
      if (what === 'type') { if (window === WICKER && box) typed = rest; else window = TYPED[rest] ?? window; if (!box) typed = '' }
      if (what === 'key' && rest === scan.key) { if (keyed()) say(`marks read ${scan.topic} {}`); else gets(scan.key) }
      if (what === 'key' && rest === 'Enter' && window === scan.type) { config.woke.off = config.woke.off.filter(m => m !== scan.module); save(); addScan() }
      if (what === 'key' && rest === 'Alt+V' && keyed()) { scans = !scans; if (how === 'key-leaks') gets('V') }
      if (what === 'key' && rest === 'Delete') typed = ''
      if (what === 'scene' && scans) {
        const name = READ.find(r => rest.includes(r[0]))?.[1]
        if (name && how !== 'reads-nothing' && (!list.includes(name) || how === 'counts-twice')) list = [list.includes(name) ? `${name} again` : name, ...list]
        setImmediate(draw)
        return '2560 1440'
      }
      setImmediate(draw)
    }
  }
  setTimeout(draw, 50)
  return app
}
