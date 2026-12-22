// Re-runs every PoE 2 data build in one go, for a new game version (PoE 2 1.0
// on Dec 11, WOKEPOET-736), then reports what changed and fails on anything a
// reader might not survive. scripts/poe2-launch-day.md is the checklist around it.
//
//   npm run poe2-refresh                     everything, fresh from every source
//   npm run poe2-refresh -- --dry-run        the same, then put every file back
//   npm run poe2-refresh -- --only areas,tree    some steps (--skip works too)
//   npm run poe2-refresh -- --report-only    no builds: compare the files as they
//                                            are now with the last commit (HEAD)
//
// More options:
//   --cached              reuse the poe2db and wiki page caches (default: read again)
//   --route-sha <sha>     the Exile-UI commit for the campaign route; default
//                         `latest` (the guide's last commit), `pinned` keeps the
//                         commit in build-poe2-route.mjs
//   --repoe <dir|download>  build from RePoE instead of the game's own files (data,
//                         areas, route, corruption, gem-levels; data reads <dir> as a folder
//                         of its files, the others always download; waystone, trials and expedition read poe2db)
//   --league <name>       poe.ninja league for the price shape check (default: the
//                         first indexed non-Standard softcore league)
//   --version <x.y.z.w>   game version for areas.json with --repoe (default: RePoE's index page)
//   --no-tests            skip the PoE 2 unit tests at the end
//   --wiki-item-text      the wiki step also rebuilds item-text.json from the wiki,
//                         so the item-text step keeps its stat and outcome lines
//                         for new items (a release day)
//   --accept-shapes       after reading the report and fixing the readers: take
//                         the new shapes as the expected ones
//                         (testing/fixtures/poe2-data-shapes.json); only when
//                         shapes are the run's only problem; not with --dry-run
//   --report <file>       where the Markdown report goes (default .poe2-refresh-report.md)
//
// Steps, in order (ids for --only/--skip):
//   data        items.ndjson, stats.ndjson, client_strings.js, built from the game's files and the trade site
//   trade       the trade site's stats/items/exchange ids (poe2-trade-sync apply + snapshot)
//   art         items.ndjson art for items with none, from poe.ninja's rows and the trade exchange list
//   areas       areas.json from the game's WorldAreas (RePoE's with --repoe)
//   route       campaign-route.json from Exile-UI's act guide
//   tree        passive-tree.json from GGG's skill tree export
//   wiki        uniques.json, bosses.json from poe2wiki.net (item-text.json too with --wiki-item-text)
//   item-text   item-text.json (Ctrl+Space gem and currency text, rune lines, trap skills) from the game's tables
//   modtiers    mod-tiers.json from poe2db
//   forgemarks  forgemarks.json (Bloodforged suffixes, their Bloodvials) from the game's mod and Conquerors currency tables
//   waystone    waystone-mods.json from the game's mod tables (poe2db's with --repoe)
//   maps        maps.json (endgame maps and their bosses) from poe2db
//   corruption  corruption.json and base-drops.json from RePoE's mods and base items
//   gem-levels  gem-levels.json (gem numbers by level, recommended supports) from the game's gem tables
//   keywords    keywords.json (the game's keyword tooltips and the phrases it links) from its keyword and stat tables
//   filter-names  filter-names.json (every base and class name, for the loot filter's safety pass) and scripts/poe2-unique-names.json (unique names, for items.ndjson's gone marks) from the game's tables
//   trials      trials.json from the game's trial tables (poe2db's with --repoe)
//   expedition  expedition-mods.json from the game's mod tables (poe2db's with --repoe)
//   ninja       poe.ninja's live PoE 2 replies against the fixtures' shapes (writes nothing)
//   tests       npx vitest run test/woke/poe2 (reads the new files)
//
// It fails (exit 1) when a step fails, a file's shape changes, a list loses
// more than half its ids, or a poe.ninja reply lacks a field the reader uses.
// It never guesses new content: it reports and stops.
import fs from 'fs'
import os from 'os'
import path from 'path'
import { execFileSync, spawnSync } from 'child_process'
import {
  FILES, ROOT, RENDERER, NINJA_READ, NINJA_SOFT, compareIds, compareShapes, ninjaShape, ninjaTypes, readDataFile, readShapes, writeShapes, currentShapes
} from './poe2-data-shape.mjs'

const UA = { 'User-Agent': 'woke-poe-trade poe2-refresh (data build)' }
const P2 = 'renderer/public/data/poe2'
const TRADE2 = 'testing/fixtures/poe2-trade2'
const STEP_TIMEOUT = 45 * 60_000

// Options: a typo or `--only=areas` must not run a full refresh instead.
const VALUE_OPTS = ['--only', '--skip', '--route-sha', '--repoe', '--league', '--version', '--report']
const FLAG_OPTS = ['--dry-run', '--report-only', '--cached', '--no-tests', '--accept-shapes', '--wiki-item-text']
function checkArgs (argv) {
  for (let i = 0; i < argv.length; i++) {
    if (VALUE_OPTS.includes(argv[i])) {
      if (argv[i + 1] === undefined || argv[i + 1].startsWith('--')) throw new Error(`${argv[i]} needs a value`)
      i++
    } else if (!FLAG_OPTS.includes(argv[i])) {
      throw new Error(`unknown option ${argv[i]} (options: ${[...VALUE_OPTS, ...FLAG_OPTS].join(' ')})`)
    }
  }
}
const arg = (name, fallback) => {
  const i = process.argv.indexOf(name)
  return i === -1 ? fallback : process.argv[i + 1]
}
const flag = (name) => process.argv.includes(name)

async function getText (url, timeout = 60_000) {
  const res = await fetch(url, { headers: UA, signal: AbortSignal.timeout(timeout) })
  if (!res.ok) throw new Error(`${url}: HTTP ${res.status}`)
  return res.text()
}
const getJson = async (url) => JSON.parse(await getText(url))

// `script` from renderer/, run in `cwd`.
function node (script, args = [], cwd = RENDERER) {
  const r = spawnSync(process.execPath, [path.resolve(RENDERER, script), ...args], { cwd, stdio: 'inherit', timeout: STEP_TIMEOUT })
  if (r.error) throw r.error
  if (r.status !== 0) throw new Error(`${path.basename(script)} exited with ${r.status}`)
}

const tmp = (name) => {
  const dir = path.join(os.tmpdir(), 'woke-poe2-refresh', name)
  fs.rmSync(dir, { recursive: true, force: true })
  fs.mkdirSync(dir, { recursive: true })
  return dir
}

function dropCache (name) {
  if (!flag('--cached')) fs.rmSync(path.join(RENDERER, name), { recursive: true, force: true })
}

// ---- steps ----
// notes: lines for the report (versions, sources, what to look at).

const STEPS = [
  {
    id: 'data',
    files: [`${P2}/en/items.ndjson`, `${P2}/en/stats.ndjson`, `${P2}/en/client_strings.js`, `${P2}/README.md`],
    run: (notes) => {
      const repoe = arg('--repoe')
      node('scripts/refresh-poe2-data.mjs', ['--no-trade-sync', ...(repoe ? ['--repoe', ...(repoe === 'download' ? [] : [repoe])] : [])])
      const readme = fs.readFileSync(path.join(ROOT, P2, 'README.md'), 'utf8')
      notes.push(`Items and stats: ${readme.match(/^Built from: (.*)$/m)?.[1] ?? '?'}`)
    }
  },
  {
    id: 'trade',
    files: [`${P2}/en/items.ndjson`, `${P2}/en/stats.ndjson`, `${TRADE2}/stats.json`, `${TRADE2}/items.json`, `${TRADE2}/static.json`],
    // Live only: on launch day the saved lists are the old game's.
    run: () => {
      node('../scripts/poe2-trade-sync.mjs', ['apply'], ROOT)
      node('../scripts/poe2-trade-sync.mjs', ['snapshot'], ROOT)
    }
  },
  {
    id: 'art',
    files: [`${P2}/en/items.ndjson`],
    run: () => node('scripts/build-poe2-item-art.mjs', arg('--league') ? ['--league', arg('--league')] : [])
  },
  {
    // Art for the rest from the game's own files (needs the game: Steam install, or --cdn).
    id: 'game-art',
    // Also writes renderer/public/images/poe2-art (not put back by a dry run, so it only reports then).
    files: [`${P2}/en/items.ndjson`],
    run: () => node('scripts/build-poe2-game-art.mjs', [...(process.env.GAME_DATA_SOURCE === 'steam' ? [] : ['--cdn']), ...(flag('--dry-run') ? ['--check'] : [])])
  },
  {
    id: 'areas',
    files: [`${P2}/areas.json`],
    run: async (notes) => {
      if (!arg('--repoe')) {
        node('scripts/build-poe2-areas.mjs', ['--game'])
        notes.push(`Areas: the game's files (${JSON.parse(fs.readFileSync(path.join(ROOT, P2, 'areas.json'), 'utf8')).version})`)
        return
      }
      const version = arg('--version') ?? (await getText('https://repoe-fork.github.io/poe2/')).match(/version\s+(\d+(?:\.\d+)+)/i)?.[1]
      if (!version) throw new Error('RePoE\'s index page shows no game version: pass --version')
      const file = path.join(tmp('areas'), 'world_areas.json')
      fs.writeFileSync(file, await getText('https://repoe-fork.github.io/poe2/world_areas.json', 120_000))
      node('scripts/build-poe2-areas.mjs', [file, version])
      notes.push(`RePoE game version: ${version}`)
    }
  },
  {
    id: 'route',
    files: [`${P2}/campaign-route.json`],
    run: async (notes) => {
      let sha = arg('--route-sha', 'latest')
      // The guide's last commit, not the repo's: Exile-UI commits often.
      const guide = 'data/english/[leveltracker] default guide 2.json'
      // Needed for `latest`; otherwise only a note (GitHub allows 60 an hour).
      let last
      try {
        last = (await getJson(`https://api.github.com/repos/Lailloken/Exile-UI/commits?per_page=1&path=${encodeURIComponent(guide)}`))[0]
        notes.push(`Exile-UI guide's last change: ${last?.sha?.slice(0, 7)} (${last?.commit?.committer?.date?.slice(0, 10)}) "${last?.commit?.message?.split('\n')[0]}"`)
      } catch (e) {
        if (sha === 'latest') throw e
        notes.push(`Exile-UI guide's last change: unknown (${e.message})`)
      }
      if (sha === 'latest') sha = last.sha
      const file = path.join(ROOT, P2, 'campaign-route.json')
      const old = fs.readFileSync(file, 'utf8')
      node('scripts/build-poe2-route.mjs', [...(sha === 'pinned' ? [] : [sha]), ...(arg('--repoe') ? ['--repoe'] : [])])
      // Same route from another commit: keep the old file (no diff to review).
      const body = (text) => { const { source, commit, ...rest } = JSON.parse(text); return JSON.stringify(rest) }
      if (body(old) === body(fs.readFileSync(file, 'utf8'))) {
        fs.writeFileSync(file, old)
        notes.push('campaign route: same steps as before, file kept')
      }
    }
  },
  {
    id: 'tree',
    files: [`${P2}/passive-tree.json`],
    run: (notes) => {
      const dir = path.join(tmp('tree'), 'poe2-skilltree-export')
      execFileSync('git', ['clone', '--quiet', '--depth', '1', 'https://github.com/grindinggear/poe2-skilltree-export', dir], { stdio: 'inherit', timeout: 600_000 })
      const subject = execFileSync('git', ['-C', dir, 'log', '-1', '--format=%h %cs %s'], { encoding: 'utf8' }).trim()
      notes.push(`GGG tree export: ${subject}`)
      node('scripts/build-poe2-tree.mjs', [path.join(dir, 'data.json')])
    }
  },
  {
    // The tree's node icons and frames from the game files (needs the game: Steam install, or --cdn).
    id: 'tree-art',
    files: ['renderer/public/images/poe2-tree/art.json'],
    run: () => node('scripts/build-poe2-tree-art.mjs', [...(process.env.GAME_DATA_SOURCE === 'steam' ? [] : ['--cdn']), ...(flag('--dry-run') ? ['--check'] : [])])
  },
  {
    id: 'wiki',
    files: [`${P2}/uniques.json`, `${P2}/bosses.json`, ...(flag('--wiki-item-text') ? [`${P2}/item-text.json`] : [])],
    run: () => node('scripts/build-poe2-wiki-data.mjs', [...(flag('--cached') ? [] : ['--fresh']), ...(flag('--wiki-item-text') ? ['--item-text'] : [])])
  },
  { id: 'item-text', files: [`${P2}/item-text.json`], run: () => node('scripts/build-poe2-item-text.mjs') },
  { id: 'emotions', files: [`${P2}/emotions.json`], run: () => node('scripts/build-poe2-emotions.mjs') },
  {
    id: 'modtiers',
    files: [`${P2}/mod-tiers.json`],
    run: () => node('scripts/build-poe2-mod-tiers.mjs', flag('--cached') ? [] : ['--fresh'])
  },
  { id: 'explicit-pools', files: [`${P2}/explicit-pools.json`], run: () => node('scripts/build-poe2-explicit-pools.mjs') },
  { id: 'forgemarks', files: [`${P2}/forgemarks.json`], run: () => node('scripts/build-poe2-forgemarks.mjs') },
  { id: 'waystone', files: [`${P2}/waystone-mods.json`], run: () => { dropCache('.poe2-waystone-cache'); node('scripts/build-poe2-waystone-mods.mjs', arg('--repoe') ? ['--poe2db'] : []) } },
  { id: 'maps', files: [`${P2}/maps.json`], run: () => { dropCache('.poe2-maps-cache'); node('scripts/build-poe2-maps.mjs') } },
  { id: 'corruption', files: [`${P2}/corruption.json`, `${P2}/base-drops.json`], run: () => { dropCache('.poe2-repoe-cache'); const r = arg('--repoe') ? ['--repoe'] : []; node('scripts/build-poe2-corruption.mjs', r); node('scripts/build-poe2-base-drops.mjs', r) } },
  { id: 'gem-levels', files: [`${P2}/gem-levels.json`], run: () => { dropCache('.poe2-repoe-cache'); node('scripts/build-poe2-gem-levels.mjs', arg('--repoe') ? ['--repoe'] : []) } },
  { id: 'keywords', files: [`${P2}/keywords.json`], run: () => node('scripts/build-keywords.mjs', ['poe2']) },
  { id: 'filter-names', files: [`${P2}/filter-names.json`, 'renderer/scripts/poe2-base-ids.json', 'renderer/scripts/poe2-unique-names.json'], run: () => node('scripts/build-poe2-filter-names.mjs') },
  { id: 'trials', files: [`${P2}/trials.json`], run: () => { dropCache('.poe2-trials-cache'); node('scripts/build-poe2-trials.mjs', arg('--repoe') ? ['--poe2db'] : []) } },
  { id: 'expedition', files: [`${P2}/expedition-mods.json`], run: () => { dropCache('.poe2-expedition-cache'); node('scripts/build-poe2-expedition-mods.mjs', arg('--repoe') ? ['--poe2db'] : []) } },
  { id: 'quest-items', files: [`${P2}/quest-items.json`], run: () => node('scripts/build-quest-items.mjs', ['poe2', ...(process.env.GAME_DATA_SOURCE === 'steam' ? ['--steam'] : []), ...(flag('--cached') ? [] : ['--fresh'])]) },
  { id: 'ninja', files: [], run: (notes, problems) => ninjaCheck(notes, problems) },
  {
    id: 'tests',
    files: [],
    run: () => {
      const npx = process.platform === 'win32' ? 'npx.cmd' : 'npx'
      const r = spawnSync(npx, ['vitest', 'run', 'test/woke/poe2', 'test/woke/poe2-'], { cwd: RENDERER, stdio: 'inherit', shell: process.platform === 'win32', timeout: STEP_TIMEOUT })
      if (r.status !== 0) throw new Error('PoE 2 tests failed (see above)')
    }
  }
]

// ---- poe.ninja ----

// The live reply shapes seen this run, kept by --accept-shapes.
const ninjaLive = {}

async function ninjaCheck (notes, problems) {
  const state = await getJson('https://poe.ninja/poe2/api/data/index-state')
  const leagues = state.economyLeagues ?? []
  notes.push(`poe.ninja PoE 2 leagues: ${leagues.map(l => `${l.name}${l.indexed ? '' : ' (not indexed yet)'}`).join(', ')}`)
  const league = arg('--league') ?? leagues.find(l => l.indexed && !l.hardcore && l.name !== 'Standard')?.name
  if (!league) throw new Error('no indexed PoE 2 league on poe.ninja: pass --league')
  notes.push(`price shapes checked on: ${league}`)
  const types = ninjaTypes()
  // The live shapes last accepted (poe2-data-shapes.json), merged per kind.
  const expected = readShapes()
  const live = { exchange: new Map(), item: new Map() }
  for (const kind of ['exchange', 'item']) {
    for (const type of types[kind]) {
      const url = `https://poe.ninja/poe2/api/economy/${kind === 'exchange' ? 'exchange' : 'stash'}/current/${kind === 'exchange' ? '' : 'item/'}overview?league=${encodeURIComponent(league)}&type=${type}`
      let reply
      try {
        reply = await getJson(url)
      } catch (e) {
        problems.push(`poe.ninja ${type}: ${e.message}`)
        continue
      }
      const shape = ninjaShape(reply)
      const rows = (reply.lines ?? []).length
      const missing = NINJA_READ[kind].filter(l => !shape.includes(l))
      // An empty category has no row fields to check, only its frame.
      const missingNow = rows ? missing : missing.filter(l => !l.startsWith('lines[]') && !l.startsWith('items[]'))
      if (missingNow.length) problems.push(`poe.ninja ${type}: the reader's fields are missing: ${missingNow.join(', ')}`)
      // ninja.ts prices nothing unless poe.ninja prices in divines with a chaos rate.
      if (reply.core?.primary !== 'divine') problems.push(`poe.ninja ${type}: prices are in "${reply.core?.primary}", not divine: ninja.ts reads no price from it`)
      else if (!(reply.core?.rates?.chaos > 0)) problems.push(`poe.ninja ${type}: no chaos rate (core.rates.chaos): ninja.ts reads no price from it`)
      const soft = rows ? NINJA_SOFT[kind].filter(l => !shape.includes(l) && (type === 'Currency' || !l.startsWith('core.rates.exalted'))) : []
      if (soft.length) notes.push(`poe.ninja ${type}: lacks ${soft.join(', ')} (the reader does without, with less)`)
      for (const l of shape) live[kind].set(l, [...(live[kind].get(l) ?? []), type])
      notes.push(`poe.ninja ${type}: ${rows} rows${rows ? '' : ' (empty: check again once the league is indexed)'}`)
      await new Promise(resolve => setTimeout(resolve, 400))
    }
    const key = `poe.ninja ${kind} replies`
    const was = expected[key] ?? []
    const d = compareShapes(was, [...live[kind].keys()].sort())
    for (const l of d.added) notes.push(`poe.ninja ${kind} reply, new field (no reader uses it): \`${l}\` [${live[kind].get(l).slice(0, 4).join(', ')}]`)
    for (const l of d.removed) notes.push(`poe.ninja ${kind} reply, field gone: \`${l}\`${NINJA_READ[kind].includes(l) ? ' ⛔ the reader uses it' : ''}`)
    ninjaLive[key] = [...live[kind].keys()].sort()
  }
}

// ---- report ----

const LIST_MAX = 40
const listLine = (label, ids) => ids.length
  ? `  - ${label} (${ids.length}): ${ids.slice(0, LIST_MAX).map(i => `\`${i.length > 90 ? i.slice(0, 87) + '…' : i}\``).join(', ')}${ids.length > LIST_MAX ? ', …' : ''}`
  : null

function headText (rel) {
  try {
    return execFileSync('git', ['-C', ROOT, 'show', `HEAD:${rel}`], { encoding: 'utf8', maxBuffer: 256 * 1024 * 1024 })
  } catch { return null }
}

/** Reads `rel` as it is in `text` (a copy written to a temp folder). */
async function readFromText (rel, text) {
  if (text == null) return null
  const root = tmp('head')
  fs.mkdirSync(path.dirname(path.join(root, rel)), { recursive: true })
  fs.writeFileSync(path.join(root, rel), text)
  return readDataFile(rel, root)
}

async function main () {
  checkArgs(process.argv.slice(2))
  const only = arg('--only')?.split(',')
  const skip = arg('--skip')?.split(',') ?? []
  if (flag('--no-tests')) skip.push('tests')
  const reportOnly = flag('--report-only')
  const dryRun = flag('--dry-run')
  const accept = flag('--accept-shapes')
  if (dryRun && accept) throw new Error('--accept-shapes keeps the new data\'s shapes and --dry-run puts that data back: use one or the other')
  const unknown = [...(only ?? []), ...skip].filter(id => !STEPS.some(s => s.id === id))
  if (unknown.length) throw new Error(`unknown step: ${unknown.join(', ')} (steps: ${STEPS.map(s => s.id).join(', ')})`)
  const steps = reportOnly ? [] : STEPS.filter(s => (!only || only.includes(s.id)) && !skip.includes(s.id))
  // The tests read the shapes fixture: they run after the compare (and --accept-shapes).
  const builds = steps.filter(s => s.id !== 'tests')
  const tests = steps.find(s => s.id === 'tests')

  // Every file a step writes (plus every data file, for the report), as it is now.
  const tracked = [...new Set([...Object.keys(FILES), ...STEPS.flatMap(s => s.files)])]
  const before = new Map(tracked.map(rel => {
    const file = path.join(ROOT, rel)
    return [rel, fs.existsSync(file) ? fs.readFileSync(file) : null]
  }))
  let restored = false
  const restore = () => {
    if (!dryRun || restored) return
    restored = true
    for (const [rel, bytes] of before) {
      const file = path.join(ROOT, rel)
      if (bytes) fs.writeFileSync(file, bytes)
      else fs.rmSync(file, { force: true })
    }
  }
  // Ctrl+C in a 25-minute dry run still puts the files back.
  process.on('SIGINT', () => {
    restore()
    console.error(dryRun ? '\nstopped: files put back' : '\nstopped: files are as far as the run got')
    process.exit(130)
  })

  const results = []
  const notes = []
  const problems = []
  const runStep = async (step) => {
    console.log(`\n=== ${step.id} ===`)
    const t0 = Date.now()
    try {
      await step.run(notes, problems)
      results.push({ id: step.id, ok: true, s: Math.round((Date.now() - t0) / 1000) })
    } catch (e) {
      console.error(`${step.id} FAILED: ${e.message}`)
      results.push({ id: step.id, ok: false, s: Math.round((Date.now() - t0) / 1000), error: e.message })
      problems.push(`step ${step.id} failed: ${e.message}`)
    }
  }

  const sections = []
  try {
    for (const step of builds) await runStep(step)

    // The trade sync adds what no export has (the game's own wordings, Ultimatum
    // option stats, exchange tags): items and stats rebuilt without it lose them.
    const ok = (id) => results.some(r => r.id === id && r.ok)
    if (ok('data') && !ok('trade')) problems.push('items and stats were rebuilt without the trade sync: run `--only trade` before shipping')

    // What changed, file by file: against the files before the run, or HEAD.
    const expected = readShapes()
    for (const rel of Object.keys(FILES)) {
      try {
        sections.push(...await compareFile(rel, reportOnly, before, expected, problems))
      } catch (e) {
        // A file whose ids can't be read changed its format too.
        problems.push(`${rel}: could not be read (${e.message}): its format changed or a step left it half written`)
        sections.push(`- \`${rel}\`: ⛔ could not be read: ${e.message}`)
      }
    }

    if (accept) {
      // Only when shapes are all that's wrong: after a failed step or fetch,
      // part of the data would be accepted as the whole.
      const others = problems.filter(p => !p.includes('shape changed'))
      if (others.length) {
        notes.push('--accept-shapes: not taken, the run has other problems')
      } else {
        writeShapes({ ...readShapes(), ...await currentShapes(), ...ninjaLive })
        notes.push('--accept-shapes: testing/fixtures/poe2-data-shapes.json now holds the new shapes')
        problems.length = 0
      }
    }

    if (tests) await runStep(tests)
  } finally {
    restore()
  }
  if (dryRun) notes.push('--dry-run: every file was put back as it was (not the gitignored page caches and .index.bin files)')

  const failed = problems.length > 0
  const report = [
    `# PoE 2 data refresh, ${new Date().toISOString().slice(0, 16).replace('T', ' ')} UTC${dryRun ? ' (dry run)' : ''}${reportOnly ? ' (compared with HEAD)' : ''}`,
    '',
    `**${failed ? 'FAILED' : 'OK'}**${problems.length ? '' : ': nothing a reader would trip on'}`,
    ...problems.map(p => `- ❌ ${p}`),
    '',
    '## Steps',
    ...(results.length ? results.map(r => `- ${r.ok ? '✅' : '❌'} ${r.id} (${r.s} s)${r.error ? `: ${r.error}` : ''}`) : ['- none (report only)']),
    '',
    '## Sources',
    ...notes.map(n => `- ${n}`),
    '',
    '## Files',
    ...sections,
    ''
  ].join('\n')
  const out = path.resolve(arg('--report', path.join(RENDERER, '.poe2-refresh-report.md')))
  fs.writeFileSync(out, report)
  console.log('\n' + report)
  console.log(`report: ${out}`)
  if (failed) {
    console.error('\nPoE 2 data refresh FAILED: read the problems above before shipping this data.')
    process.exit(1)
  }
}

// One file's part of the report.
async function compareFile (rel, reportOnly, before, expected, problems) {
  const old = reportOnly ? await readFromText(rel, headText(rel)) : await readFromText(rel, before.get(rel)?.toString('utf8'))
  const now = await readDataFile(rel)
  if (!now) {
    problems.push(`${rel} is missing`)
    return [`- \`${rel}\`: ⛔ missing`]
  }
  const lines = []
  if (old?.version !== now.version && now.version) lines.push(`  - version: ${old?.version ?? '?'} → ${now.version}`)
  for (const [name, ids] of Object.entries(now.ids)) {
    const d = compareIds(old?.ids[name] ?? {}, ids)
    const total = Object.keys(ids).length
    const was = Object.keys(old?.ids[name] ?? {}).length
    if (d.added.length || d.removed.length || d.changed.length) {
      lines.push(`  - **${name}**: ${was} → ${total} (+${d.added.length} −${d.removed.length}, ${d.changed.length} changed)`)
      for (const l of [listLine('new', d.added), listLine('removed', d.removed), listLine('changed', d.changed)]) if (l) lines.push('  ' + l)
    }
    if (was > 0 && (total === 0 || d.removed.length > was / 2)) problems.push(`${rel}: ${name} lost ${d.removed.length} of ${was} (more than half): a source probably changed its format`)
  }
  const s = compareShapes(expected[rel] ?? [], now.shape)
  if (s.added.length || s.removed.length) {
    lines.push('  - ⛔ **shape changed** (readers expect testing/fixtures/poe2-data-shapes.json):')
    for (const l of s.removed) lines.push(`    - gone: \`${l}\``)
    for (const l of s.added) lines.push(`    - new: \`${l}\``)
    problems.push(`${rel}: shape changed (${s.removed.length} gone, ${s.added.length} new)`)
  }
  return [`- \`${rel}\`${lines.length ? '' : ': no change'}`, ...lines]
}

try {
  await main()
} catch (e) {
  console.error(`poe2-refresh: ${e.message}`)
  process.exit(1)
}
