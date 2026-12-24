// The on-screen reads in both apps: saved screenshots as the game, real keys,
// the time from the key to the marks, and whether a read with the marks up stays the same.
//   node run.mjs <today's exe> <native exe> <press exe> <out folder> [passes] [apps] [games]
// Run it from spike/native/tools/reads: the screenshots are the repository's.
// Each app keeps its own data in the out folder; no real profile is read or written.
// It takes the keyboard and the mouse. PoE must be closed and the screen unlocked;
// Alt+Tab ends it. The answer is in <out>/reads.md, with pictures in <out>/shots.
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { spawn, spawnSync, execFileSync } from 'node:child_process'

const here = path.dirname(fileURLToPath(import.meta.url))
const repo = path.join(here, '../../../..')
const [today, native, presser, out] = process.argv.slice(2, 6).map(p => path.resolve(p))
const passes = +(process.argv[6] ?? 5)
const apps = (process.argv[7] ?? 'today,native').split(',')
const games = (process.argv[8] ?? 'poe1,poe2').split(',')
const wait = ms => new Promise(resolve => setTimeout(resolve, ms))
const tasks = execFileSync('tasklist', ['/FO', 'CSV', '/NH'], { encoding: 'utf8' }).toLowerCase()
if (tasks.includes('"pathofexile')) throw new Error('Path of Exile is running: close it first.')
if (tasks.includes('"logonui.exe"')) throw new Error('The screen is locked.')
fs.mkdirSync(out, { recursive: true })

const ONCE = 'Ctrl + Alt + E', READ = 'Alt + Q', WATCH = 'Ctrl + Alt + Q', TREE = 'Alt + T'
// Name, picture, mouse, key, key again with the marks up, key that ends it.
const SCENES = {
  poe1: [
    ...['17', '18', '20', '23', 'two'].map(n => [`essence-${n}`, `essence-real-${n}`, '1280,1300', ONCE, ONCE, '']),
    ['passive-out', 'passive-tree-real-zoomed-out', '1280,1300', TREE, '', TREE],
    ['atlas-out', 'atlas-tree-real-zoomed-out', '200,900', TREE, '', TREE],
    ['atlas-in', 'atlas-tree-real-zoomed-in', '200,900', TREE, '', TREE]
  ],
  poe2: [
    ['combos-1080p', 'runeshape-combos-1080p', '1400,900', READ, WATCH, WATCH],
    ['combos-1440p', 'runeshape-combos-1440p-orbs', '1900,1200', READ, WATCH, WATCH],
    ['rumours', 'runeshape-rumours', '1400,900', READ, WATCH, WATCH],
    ['map', 'runeshape-map-tooltip', '1010,250', READ, WATCH, WATCH],
    ['island', 'runeshape-island-panel-1440p', '684,961', READ, WATCH, WATCH]
  ]
}
const TITLES = { poe1: 'Woke reads 1', poe2: 'Woke reads 2' }
const MADE = path.join(here, '../../goldens/over/trees')
const HIDDEN = { wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 5, y: 12 } }
const TOOLS = {
  poe1: [
    { wmType: 'woke-essence-scan', hotkey: null, onceHotkey: ONCE, flagTypes: ['Misery', 'Envy', 'Dread', 'Scorn'], valueAlertChaos: 50, autoInMaps: false, iconWhenOff: true },
    { wmType: 'woke-pob-builds', buildsDir: MADE, pobExe: '', pinned: [], activeBuild: 'Showcase.xml', followChars: {}, treeHotkey: TREE },
    { wmType: 'woke-atlas-strategies', dataUrl: '', selectedId: 1, strategies: [{ id: 1, name: 'Breach threads', folder: '', league: '', tags: [], treeUrl: fs.readFileSync(path.join(MADE, 'atlas.txt'), 'utf8'), threads: [], scarabs: '', device: '', regex: '', notes: '' }] }
  ],
  poe2: [{ wmType: 'woke-runeshape-scan', hotkey: WATCH, scanHotkey: READ, keysQV: true, keysQ1: true, carryHotkey: 'Alt + G', resetHotkey: 'Ctrl + Alt + G', weights: {}, carried: [], glyphs: [], showPrices: true, showRumours: true, area: null }]
}
const profile = game => path.join(out, `today-${game}`)

// Today's app writes its own settings on a first start; the tools' keys go in there.
async function setUp (game) {
  const dir = path.join(profile(game), 'appdata', 'woke-poe-trade', 'apt-data')
  fs.mkdirSync(dir, { recursive: true })
  fs.writeFileSync(path.join(dir, 'woke-app.json'), JSON.stringify({ wizardShown: true, autoUpdate: false, crashPrompt: false, game, gameChosen: true }))
  const app = spawn(today, ['--no-updates'], { stdio: 'ignore', env: { ...process.env, WOKE_USER_DATA: profile(game), WOKE_QUIT_AFTER: '20000' } })
  let left = null
  app.on('exit', code => { left ??= code ?? -1 })
  for (let i = 0; i < 60 && left == null; i++) await wait(1000)
  if (left == null) { spawnSync('taskkill', ['/F', '/T', '/PID', String(app.pid)]); await wait(2500) }
  const file = path.join(dir, 'config.json')
  const config = JSON.parse(fs.readFileSync(file, 'utf8'))
  for (const tool of TOOLS[game]) {
    const old = config.widgets.find(w => w.wmType === tool.wmType)
    if (old) Object.assign(old, { ...tool, wmWants: 'hide' })
    else config.widgets.push({ ...HIDDEN, ...tool, wmId: Math.max(0, ...config.widgets.map(w => w.wmId)) + 1 })
  }
  config.windowTitle = TITLES[game]
  fs.writeFileSync(file, JSON.stringify(config))
}

const rows = []
for (const game of games) {
  await setUp(game)
  const list = path.join(out, `scenes-${game}.txt`)
  fs.writeFileSync(list, SCENES[game].map(([name, png, ...more]) => [name, path.join(repo, 'testing/fixtures/screens', `${png}.png`), ...more].join('\t')).join('\n'))
  const none = path.join(out, 'none')
  fs.mkdirSync(none, { recursive: true })
  for (const app of apps) {
    const kept = path.join(out, 'native-kept')
    fs.rmSync(path.join(kept, 'settings.json'), { force: true })
    const cmd = app === 'today' ? [today, '--no-updates', '--force-prefers-reduced-motion'] : [native, '--log', '--title', TITLES[game]]
    const env = { ...process.env, READS: list, PRESS_PASSES: String(passes), PRESS_TAG: `"app":"${app}","game":"${game}",`, WOKE_NO_SEARCH: '1', WOKE_FADE: '0', WOKE_USER_DATA: profile(game), WOKE_NATIVE_KEPT: kept }
    const r = spawnSync(presser, [TITLES[game], none, path.join(out, 'shots', `${app}-${game}`), 'reads', '20000', '--', ...cmd], { encoding: 'utf8', env, timeout: 900000, maxBuffer: 2 ** 28 })
    fs.writeFileSync(path.join(out, `log-${app}-${game}.txt`), r.stdout + r.stderr)
    for (const l of r.stdout.split('\n')) if (l.startsWith('{')) { console.log(l); rows.push(JSON.parse(l)) }
    if (r.status) console.log(`${app} ${game}: ended with ${r.status}: ${r.stderr.slice(-600)}`)
    await wait(2000)
  }
}

const mid = l => { const s = l.filter(v => v != null).sort((a, b) => a - b); return s.length ? Math.round(s[s.length >> 1]) : '-' }
const top = l => { const s = l.filter(v => v != null); return s.length ? Math.round(Math.max(...s)) : '-' }
const table = ['| Read | App | Key to marks, middle ms | Slowest | Marks off while read again, ms | Pixels other after it | Missed |', '|---|---|---|---|---|---|---|']
for (const game of games) for (const [name] of SCENES[game]) for (const app of apps) {
  // The first pass starts things up: it counts for the pictures only.
  const mine = rows.filter(r => r.app === app && r.game === game && r.read === name && (r.pass > 0 || passes === 1 || r.skipped))
  if (!mine.length) continue
  table.push(mine[0].skipped ? `| ${name} | ${app} | ${mine[0].skipped} |||||` : `| ${name} | ${app} | ${mid(mine.map(r => r.marks))} | ${top(mine.map(r => r.marks))} | ${mid(mine.map(r => r.blink))} | ${top(mine.map(r => r.moved))} | ${mine.filter(r => r.marks == null).length} of ${mine.length} |`)
}
fs.writeFileSync(path.join(out, 'reads.md'), table.join('\n') + '\n')
console.log(table.join('\n'))
