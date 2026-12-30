// The parts of parts/tools.mjs over a made-up player: they pass with an app that is right, and fail with one thing wrong.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import areas, { REST, atRest } from './parts/tools.mjs'

const repo = fileURLToPath(new URL('../../../../', import.meta.url)), PLACE = [100, 100, 20, 20]
const WHOLE = `# WOKE-LOOT-FILTER-EDITOR\n${'Show\n'.repeat(1001)}Show # $type->woke->rest $tier->unknown\n\tSetBackgroundColor 100 0 100 255\n`
const LINE = 'paste[/itemfilter Loot filter (woke)]'

/** The app, the game and the player at once, as far as these parts go. */
function made (game, how, kept) {
  const folder = path.join(kept, 'user/Documents/My Games', game === 2 ? 'Path of Exile 2' : 'Path of Exile')
  const [type, prop, key, topic] = game === 2 ? ['woke-runeshape-scan', 'scanHotkey', 'Alt+Q', 'runeshape-scan'] : ['woke-essence-scan', 'hotkey', 'Alt+V', 'essence-scan']
  fs.mkdirSync(folder, { recursive: true }); fs.mkdirSync(path.join(kept, 'apt-data'))
  fs.writeFileSync(path.join(kept, 'apt-data/config.json'), JSON.stringify({ widgets: how === 'no-entry' ? [] : [{ wmType: type, [prop]: key.replace('+', ' + ') }] }))
  let front = true, places = {}, clip = '', got = [], said = [], pinned = false
  const keys = {
    'Ctrl+D': () => { got.push('Ctrl+C'); if (how === 'copies-other') got.push('D'); said.push('check: copied'); if (how === 'keeps-clipboard') clip = 'the item'; front = false; places = { close: PLACE, ...(how === 'no-listings' ? {} : { 'listing-0': PLACE }) } },
    'Ctrl+P': () => { if (front) { if (how !== 'pin-stays') places = {} } else pinned = true },
    Escape: () => { front = true; if (!pinned || how === 'unpinned') places = {} },
    'Alt+Shift+F': () => { front = false; places = { 'loot-filter': PLACE, ladder: PLACE, save: PLACE, close: PLACE } },
    [key]: () => { if (how === 'deaf') got.push(key.at(-1)); else said.push(`marks read ${topic} []`) }
  }
  const taps = {
    save: () => { fs.writeFileSync(path.join(folder, 'Loot filter (woke).filter'), how === 'half' ? WHOLE.slice(0, -30) : WHOLE); places['new-file'] = places.done = PLACE; if (how === 'types-early') got.push(LINE) },
    done: () => { delete places['new-file']; got.push(...(how === 'twice' ? [LINE, LINE] : [LINE])) },
    close: () => { places = {} }
  }
  const p = {
    wait: async (what, ms) => { for (const end = Date.now() + Math.min(ms, 60); ;) { const v = await what(); if (v || Date.now() > end) return v; await new Promise(resolve => setTimeout(resolve, 10)) } },
    act: async line => { if (line === 'clip') return clip; if (line.startsWith('clip ')) clip = line.slice(5); return line === 'memory' ? `900 ${how === 'holds-much' ? REST.mb + 1 : REST.mb}` : 'true' },
    item: async name => assert.ok(fs.existsSync(path.join(repo, 'testing/fixtures', name)), name),
    key: async k => { assert.ok(keys[k], `the key ${k}`); keys[k]() }, tap: async (_, name) => { assert.ok(places[name], name); taps[name]() },
    front: async () => front, handed: async () => !front, overlay: async on => { front = !on }, got: async () => { const all = got.join(' '); got = []; return all },
    mark: () => { said = [] }, said: line => said.some(l => l.includes(line)),
    place: (_, name) => places[name] ?? null, filters: async () => folder, tidy: async () => 'rested', errors: []
  }
  p.at = async (of, name) => p.place(of, name)
  p.gone = async (of, name) => !p.place(of, name)
  return p
}
async function played (id, game, how = '') {
  const kept = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-tools-')), checks = []
  try {
    const p = made(game, how, kept), one = areas[0].parts.find(q => q.id === id)
    // A line more each time it's looked at. The first is of what came before, and one slow moment is let go.
    const took = [REST.ms * 9, REST.ms * 9, how === 'never-rests' ? REST.ms + 1 : 4], lines = []
    const s = { player: p, kept, get log () { lines.push(`  app: wakes in 10 s: 31 ms, by cycles ${took[Math.min(lines.length, 2)]} (app 31/4.0; threads: main 0/1.0); nothing woke`); return [...lines] } }
    await one.run(s, { check: (name, ok) => { checks.push({ name, ok: !!ok }); return !!ok }, note: n => { checks.notes = [...checks.notes ?? [], n] } }, { game, repo, screen: { w: 2560, h: 1440, dpi: 144 } })
    return checks
  } finally { fs.rmSync(kept, { recursive: true, force: true }) }
}
const WRONG = {
  'price-check-window': [['keeps-clipboard', /clipboard is as it was/], ['no-listings', /listings come/], ['copies-other', /only the copy/], ['unpinned', /window stays/], ['pin-stays', /pin key again/]],
  'filter-first-save': [['half', /writes the whole filter/], ['types-early', /nothing is typed before/], ['twice', /typed, once/]],
  'idle-over-the-game': [['never-rests', /ms or less/], ['holds-much', /MB or less/]],
  'scan-key-from-the-start': [['no-entry', /entry is saved/], ['deaf', /reads the screen.*not the game's/]]
}
test('the line of a rest is read as the app writes it', () => {
  const by = fs.readFileSync(path.join(repo, 'spike/native/crates/app/src/wakes.rs'), 'utf8')
  assert.ok(by.includes('"wakes in {} s: {:.0} ms, by cycles {:.1} ({}; threads: {}); {}"'))
  assert.deepEqual({ ...atRest('   9.00    app: wakes in 10 s: 31 ms, by cycles 4.2 (app 31/4.2; threads: main 0/1.0); nothing woke') }, { seconds: 10, ms: 4.2, by: 'app 31/4.2; threads: main 0/1.0); nothing woke' })
  assert.equal(atRest('app: ready'), null)
})
describe('the tools on the real screen', { concurrency: 16 }, () => {
  test('every part is tried here', () => assert.deepEqual(areas.flatMap(a => a.parts.map(p => p.id)), Object.keys(WRONG)))
  for (const [id, all] of Object.entries(WRONG)) {
    for (const game of [1, 2]) test(`${id} passes with an app that is right, PoE ${game}`, async () => {
      const checks = await played(id, game)
      assert.ok(checks.length > 2)
      assert.deepEqual(checks.filter(c => !c.ok), [])
      if (id === 'price-check-window') assert.match(checks.notes.join(), /had the keyboard \d+ ms after/)
    })
    for (const [how, why] of all) test(`${id} fails with one that is wrong: ${how}`, async () => assert.match((await played(id, 1, how)).filter(c => !c.ok).map(c => c.name).join('; '), why))
  }
})
