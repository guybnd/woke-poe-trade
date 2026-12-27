// What the window parts wait for in the app's log is written there as they look for it.
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'

const here = p => fs.readFileSync(new URL(p, import.meta.url), 'utf8')
test('each line of the tools that a part looks for is one the app writes', () => {
  const says = here('../../crates/app/src/tools.rs')
  const looks = [...here('./parts/windows.mjs').matchAll(/\.said\((['"])(.+?)\1\)/g)].map(m => m[2])
  assert.ok(looks.filter(l => l.startsWith('tools: ')).length >= 2)
  // `said` finds a line by its start: one without its "tools: " is never found.
  for (const l of looks.filter(l => /page|browser window/.test(l))) assert.ok(says.includes(`"${l}`), l)
})

test('the keys `wants` gives a tool are those it gives itself as it is added', async () => {
  const { KEYS, wants } = await import('./parts/windows.mjs')
  const web = p => here(`../../../../renderer/src/web/woke/${p}`)
  const from = { 'woke-map-mods': 'map-mods', 'woke-essence-scan': 'essence-scan', 'woke-runeshape-scan': 'runeshape', 'woke-loot-filter': 'loot-filter' }
  const named = Object.fromEntries([...(web('shared/scan-key.ts') + web('runeshape/widget.ts') + web('loot-filter/widget.ts')).matchAll(/const (\w+_KEY) = '(.+?)'/g)].map(m => [m[1], m[2]]))
  for (const [type, folder] of Object.entries(from)) {
    const init = /export function init\w+Widget \(w: \w+\) \{\n([\s\S]*?)\n\}/.exec(web(`${folder}/widget.ts`))[1]
    const own = Object.fromEntries([...init.matchAll(/^ {2}(?:if \(w\.\w+ === undefined\) )?w\.(\w*[hH]otkey) = (?:'(.+?)'|(\w+_KEY))$/gm)].map(m => [m[1], m[2] ?? named[m[3]]]))
    // Native's own: Watch has a key, and carrying one that's easier to reach.
    if (type === 'woke-runeshape-scan') {
      const rust = name => new RegExp(`const ${name}: &str = "(.+?)"`).exec(here('../../crates/settings/src/upgrade.rs'))[1]
      Object.assign(own, { hotkey: rust('WATCH_KEY'), carryHotkey: rust('CARRY_KEY'), [rust('KEYS_JX')]: true })
    }
    assert.deepEqual(KEYS[type], own, type)
  }
  // No other tool has keys of its own that its page doesn't fill in for a saved one.
  // Craft has one, and every new player's settings hold Craft with it.
  for (const game of [1, 2]) assert.ok(JSON.parse(here(`../../crates/settings/data/poe${game}.json`)).default.widgets.some(w => w.wmType === 'woke-craft' && w.hotkey), `craft, PoE ${game}`)
  const more = fs.readdirSync(new URL('../../../../renderer/src/web/woke', import.meta.url)).filter(d => ![...Object.values(from), 'craft'].includes(d)).filter(d => { try { return /\n {2}w\.\w*[hH]otkey = (?!null)/.test(web(`${d}/widget.ts`)) } catch { return false } })
  assert.deepEqual(more, [])
  const c = { widgets: [{ wmId: 4, wmType: 'menu' }] }
  assert.deepEqual([wants(c, 'woke-map-mods').hotkey, wants(c, 'woke-map-mods').wmFlags, c.widgets.length], ['Alt + M', ['invisible-on-blur'], 2])
  assert.equal(wants(c, 'woke-essence-scan', { hotkey: 'Ctrl + Alt + V' }).hotkey, 'Ctrl + Alt + V')
})

test('a window drawn beside its place is seen, by each of three edges', async () => {
  const { edgesOff, movedTo } = await import('./parts/tool-windows.mjs'), { Picture } = await import('./png.mjs')
  const drawn = ([x, y, w, h]) => {
    const pic = new Picture(400, 300, Buffer.alloc(400 * 300 * 3, 60))
    for (let j = y; j < y + h; j++) pic.data.fill(12, (j * 400 + x) * 3, (j * 400 + x + w) * 3)
    return Object.assign(pic, { each: 3 })
  }
  const box = [100, 60, 200, 150]
  assert.deepEqual(edgesOff(drawn(box), box), { left: 0, right: 0, below: 0 })
  assert.deepEqual(edgesOff(drawn([108, 65, 200, 150]), box), { left: -8, right: 8, below: 5 })
  assert.deepEqual(edgesOff(drawn([0, 0, 1, 1]), box), { left: null, right: null, below: null })
  // Today's panels are 135 % as big on a page 1440 high, and 105 % on one of 1152 (ui/scale.ts).
  assert.deepEqual(movedTo([400, 200, 300, 40], [2560, 1440], [2048, 1152], 1), [320, 160, 233, 31])
})
