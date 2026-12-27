// A made-up PoB builds for the parts of parts/builds.mjs: its window, tree, icon and card. It reads the made-up
// player's builds folder and writes the settings, as the real one does. `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'
import { BUILDS, POB } from '../parts/builds.mjs'

const kept = process.env.WOKE_NATIVE_KEPT
const inside = ([x, y], b) => !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]
const HAS = { Leveling: 'your-level', Gear: 'gear', Filter: 'rules', Trades: 'trades', Notes: 'my-notes' }

export default ({ game, how, say, where, gets }) => {
  const file = path.join(kept, 'apt-data/config.json'), folder = path.join(kept, 'user/Documents', BUILDS[game].docs, 'Builds')
  const config = JSON.parse(fs.readFileSync(file, 'utf8')), tool = config.widgets.find(w => w.wmType === POB)
  tool.fieldsGame = `poe${game}`
  const save = () => fs.writeFileSync(file, JSON.stringify(config))
  let front = true, mouse = [5, 5], window = false, card = false, all = [], shut = new Set(), now = null, tab = 'Leveling', tree = false, near = false, totals = false, typed = '', noting = false, was = false, places = {}
  const on = name => inside(mouse, places[name])
  const read = () => {
    const walk = at => fs.readdirSync(path.join(folder, at), { withFileTypes: true }).flatMap(e => (e.isDirectory() ? walk(e.name) : [{ rel: path.posix.join(at, e.name), name: e.name.slice(0, -4), folder: at, level: /<Build[^>]*\blevel="(\d+)"/.exec(fs.readFileSync(path.join(folder, at, e.name), 'utf8'))?.[1] }]))
    all = walk('')
    if (how === 'misses-one') all = all.slice(1)
  }
  read()
  const used = () => (all.some(b => b.rel === tool.activeBuild) ? tool.activeBuild : null)
  const ICON = [900, 1300, 40, 40], CARD = [900, 900, 400, 390], W = [100, 100, 1000, 800], TREE = [100, 10, 500, 80]
  function draw () {
    const dock = {}, seen = {}, words = {}
    if (used()) dock['icon pob-builds'] = ICON
    if (used() && card) {
      const [x, y] = dock['card pob-builds'] = CARD
      seen.who = [x + 5, y + 5, 200, 20]; seen['link-0'] = [x + 5, y + 40, 90, 20]; seen['link-1'] = [x + 100, y + 40, 90, 20]
      if (game === 1 || how === 'draws-in-2') seen.draw = [x + 5, y + 100, 300, 24]
    }
    if (window) {
      seen[POB] = tree ? [100, 0, 1720, 900] : W
      seen.close = [600, 105, 22, 22]; seen.list = [100, 130, 380, 760]
      let y = 140
      const folders = new Set()
      for (const b of all) {
        if (b.folder && !folders.has(b.folder)) { folders.add(b.folder); words[b.folder] = [110, y, 200, 20]; y += 44 }
        if (shut.has(b.folder)) continue
        words[b.name] = [130, y, 200, 20]; words[`Some skill · Class · lvl ${b.level}`] = [130, y + 22, 200, 16]
        if (b.rel === used()) seen.used = [112, y, 14, 14]
        y += 44
      }
      if (now) {
        seen.detail = [490, 130, 400, 760]
        seen['use-build'] = [500, 160, 100, 22]; seen['open-tree'] = [620, 160, 100, 22]
        Object.keys(HAS).forEach((t, i) => { seen[`tab-${t}`] = [500 + i * 70, 200, 60, 24] })
        seen[how === 'empty-tab' && tab === 'Gear' ? 'nothing' : HAS[tab]] = [500, 240, 380, 300]
      }
      if (tree) {
        seen['tree-map'] = TREE; seen['tree-close'] = [1780, 110, 22, 22]; seen.totals = [1600, 110, 80, 22]
        if (totals) for (let i = 0; i < 6; i++) seen[`total-${i}`] = [1600, 220 + i * 24, 180, 22]
      }
    }
    places = { ...dock, ...seen, ...words }
    // The build beside the list has the same name in it.
    const twice = [...Object.entries(words), ...(window && now ? [[now, [500, 135, 200, 20]]] : [])]
    where(dock, {}, 'dock'); say(`overlay where ${JSON.stringify({ areas: Object.entries(seen), words: twice })}`)
  }
  function open () { window = true; read(); if (!now && used() && how !== 'opens-on-none') now = all.find(b => b.rel === used()).name }
  function click () {
    noting = false
    const row = window && all.find(b => on(b.name)), dir = window && all.find(b => b.folder && on(b.folder))
    if (window && on('close')) window = tree = false
    else if (row) now = row.name
    else if (dir) shut.has(dir.folder) ? shut.delete(dir.folder) : shut.add(dir.folder)
    else if (window && on('use-build')) { if (how !== 'use-lost') tool.activeBuild = all.find(b => b.name === now).rel; save() } else if (window && on('open-tree')) { tree = true; near = totals = false } else if (tree && on('tree-close')) { tree = false; if (how === 'tree-takes-window') window = false } else if (tree && on('totals')) totals = how !== 'no-totals'
    else if (window && on('my-notes') && tab === 'Notes') noting = true
    else if (window && now && Object.keys(HAS).some(t => on(`tab-${t}`))) tab = Object.keys(HAS).find(t => on(`tab-${t}`))
    else if (card && on('draw')) { if (how !== 'says-nothing') say('note: Open the passive tree first (no tree found on screen).'); if (how !== 'card-stays') card = false } else if (inside(mouse, ICON) && used()) { if (how !== 'icon-dead') { card = false; front = false; now = null; open() } } else if (front) gets('click')
  }
  const app = {
    get front () { return front },
    // The window stays as it was while the overlay is shut.
    set front (v) {
      if (v) { was = window; window = false } else { window = was; if (how !== 'reads-once') read() }
      front = v
      setImmediate(draw)
    },
    picture: () => (tree ? near && how !== 'no-zoom' ? [190, 150, 90] : [90, 80, 60] : [10, 10, 10]),
    heard (what, rest) {
      const n = rest.split(' ').map(Number)
      if (['move', 'click', 'right'].includes(what)) {
        mouse = n
        if (what === 'move') card = !!used() && (inside(mouse, ICON) || (card && inside(mouse, CARD)))
        if (how === 'card-leaks' && card) gets('move')
      }
      if (what === 'click') click()
      if (what === 'wheel' && tree && on('tree-map')) near = true
      if (what === 'type') { if (noting) { if (how !== 'note-lost') tool.myNotes = { [all.find(b => b.name === now).rel]: rest }; save() } else typed = rest }
      if (what === 'key' && rest === 'Enter' && typed === 'pob builds') { open(); typed = '' }
      setImmediate(draw)
      if (what === 'enter' || what === 'leave') return 'true'
    }
  }
  setTimeout(draw, 50)
  return app
}
