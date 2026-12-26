// The tests a change needs, by module, instead of all of them.
//
//   node tools/affected.mjs                  what this branch changed that no other pushed branch has, committed or not
//   node tools/affected.mjs --base <commit>  since that commit
//   node tools/affected.mjs --else <commit>  since that commit, if every commit of this branch is in another one too
//   node tools/affected.mjs --commit <commit>  what that one commit changed
//   node tools/affected.mjs --run            runs the module tests and the compile check (not the app parts)
//   node tools/affected.mjs --run --profile quick   with that profile of Cargo.toml, not cargo's own for tests
//   node tools/affected.mjs --run --no-check the module tests alone: on GitHub, where a job of its own compiles everything
//
// Three layers:
//   tests    the changed modules' own, and those of the modules in SHOWS that put their results on screen
//   check    everything that uses a changed module still compiles
//   parts    the app test's parts for the changed modules (tools/test), for a change in how the app behaves
// All tests and all parts are for a release, not for each change.
import fs from 'node:fs'
import path from 'node:path'
import { execFileSync, spawnSync } from 'node:child_process'
import { fileURLToPath, pathToFileURL } from 'node:url'

const native = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const PREFIX = 'spike/native/'

/** Who shows a module's results: their tests can break when only its behaviour changes. */
export const SHOWS = {
  core: ['price', 'loot'],
  price: ['panel'],
  net: ['panel'],
  loot: ['filter-ui'],
  settings: ['settings-window'],
  ui: ['panel', 'dock'],
  window: ['pages'],
  feature: ['dock'],
  screen: ['reads'],
  sessions: ['trades']
}

/** A module's files in tools/test/parts. */
export const PARTS = {
  atlas: ['atlas'],
  background: ['log'],
  'boss-runs': ['boss-runs'],
  builds: ['builds'],
  campaign: ['campaign'],
  challenges: ['small-tools'],
  craft: ['craft-windows'],
  desktop: ['desktop'],
  dock: ['toolbar'],
  'filter-ui': ['loot-filter', 'loot-editor'],
  'item-info': ['item-info'],
  jewels: ['jewel-windows'],
  loot: ['loot-filter'],
  'map-mods': ['map-mods'],
  market: ['market-windows'],
  mechanics: ['small-tools'],
  'net-worth': ['net-worth'],
  over: ['over'],
  panel: ['price-check'],
  price: ['price-check'],
  reads: ['reads', 'scan-results'],
  'regex-library': ['small-tools'],
  screen: ['reads'],
  scrying: ['small-tools'],
  'search-box': ['ctrl-space'],
  searches: ['trade-windows'],
  sessions: ['sessions'],
  settings: ['settings'],
  'settings-window': ['settings'],
  setup: ['import'],
  tab: ['tab'],
  trades: ['trade-windows']
}

/** Changed here, everything is tested: these reach every module without being one. */
const EVERYTHING = [/^Cargo\.(toml|lock)$/, /^vendor\//]
/**
 * Files outside the modules that tests read. Paths in the code are often put together from pieces, so this asks
 * for the folder's name only: too many modules now and then, never one too few.
 */
export function readers (full, all) {
  const golden = full.match(/^spike\/native\/goldens\/(?:([^/]+)\/)?/)
  if (golden) {
    const at = golden[1] ?? full.split('/').at(-1).split('.')[0].split('-')[0]
    // "goldens/price/…" as one text, or "price/…" and join("price") in a file that speaks of goldens.
    const whole = new RegExp(`goldens/${at}\\b`), piece = new RegExp(`"/?${at}/|join\\("${at}"\\)|"${at}-(poe|\\{)`)
    return Object.keys(all).filter(m => m === (golden[1] ?? 'core') || all[m].files.some(t => t.includes('goldens') && (whole.test(t) || piece.test(t))))
  }
  const shared = full.startsWith('spike/native/tests-items/') ? 'tests-items' : full.startsWith('testing/fixtures/') ? 'fixtures' : full.startsWith('renderer/public/') || /^renderer\/src\/.*\.json$/.test(full) ? 'renderer' : null
  if (!shared) return null
  // A folder of fixtures no module names is told of instead: main says so.
  const folder = full.match(/^testing\/fixtures\/([^/]+)\//)?.[1]
  if (folder && !Object.values(all).some(m => new RegExp(`["'/]${folder}["'/]`).test(m.files.join('\n')))) return []
  return Object.keys(all).filter(m => all[m].files.some(t => t.includes(shared)))
}
const rust = dir => !fs.existsSync(dir) ? [] : fs.readdirSync(dir, { withFileTypes: true }).flatMap(e => e.isDirectory() ? rust(path.join(dir, e.name)) : e.name.endsWith('.rs') ? fs.readFileSync(path.join(dir, e.name), 'utf8') : [])

/** Nothing to test: words and pictures. */
const NOTHING = [/\.md$/, /^pictures\//, /^results\//, /^PROVEN/]

export function modules (root = native) {
  const out = {}
  for (const name of fs.readdirSync(path.join(root, 'crates')).sort()) {
    const file = path.join(root, 'crates', name, 'Cargo.toml')
    if (!fs.existsSync(file)) continue
    const text = fs.readFileSync(file, 'utf8')
    const uses = new Set(), forTests = new Set()
    let section = ''
    for (const line of text.split(/\r?\n/)) {
      if (line.startsWith('[')) section = line
      const m = line.match(/path = "\.\.\/([^"/]+)"/)
      if (m) (section.includes('dev-dependencies') ? forTests : uses).add(m[1])
    }
    out[name] = { package: text.match(/^name = "([^"]+)"/m)[1], uses, forTests, files: rust(path.join(root, 'crates', name)) }
  }
  return out
}

/** `files` as git names them, from the repository's root. */
export function affected (files, all) {
  const changed = new Set(), reads = new Set(), unknown = []
  let everything = false
  for (const full of files) {
    const by = readers(full, all)
    if (by) { by.forEach(m => reads.add(m)); if (!by.length) unknown.push(full); continue }
    if (!full.startsWith(PREFIX)) continue
    const f = full.slice(PREFIX.length)
    if (EVERYTHING.some(r => r.test(f))) { everything = true; continue }
    const module = f.match(/^crates\/([^/]+)\//)?.[1]
    if (module && all[module]) { if (!/\.md$/.test(f)) changed.add(module); continue }
    if (!NOTHING.some(r => r.test(f))) unknown.push(f)
  }
  if (everything) return { everything, changed: [...changed], tests: Object.keys(all), check: [], parts: [], unknown }
  const tests = new Set([...changed, ...reads])
  for (const m of changed) for (const s of SHOWS[m] ?? []) tests.add(s)
  // Whatever uses a changed module, straight or through another; then those whose tests use any of these.
  const reached = new Set(changed), queue = [...changed]
  while (queue.length) {
    const m = queue.pop()
    for (const [name, x] of Object.entries(all)) if (x.uses.has(m) && !reached.has(name)) { reached.add(name); queue.push(name) }
  }
  for (const [name, x] of Object.entries(all)) if ([...x.forTests].some(d => reached.has(d))) reached.add(name)
  return {
    everything,
    changed: [...changed].sort(),
    tests: [...tests].sort(),
    check: [...reached].filter(m => !tests.has(m)).sort(),
    parts: [...new Set([...changed].flatMap(m => PARTS[m] ?? []))].sort(),
    unknown
  }
}

const git = (...a) => execFileSync('git', a, { cwd: native, encoding: 'utf8', maxBuffer: 1 << 28 }).split('\n').filter(Boolean)

/** Where this branch's own work begins: after the newest commit that another pushed branch has too. */
export function ownBase (otherwise, ask = git) {
  const branch = ask('rev-parse', '--abbrev-ref', 'HEAD')[0]
  // For --remotes the pattern begins after refs/remotes/. With that in it, it leaves out nothing, and a branch that
  // was pushed counts as another one: no tests at all.
  const own = ask('rev-list', '--topo-order', 'HEAD', '--not', `--exclude=origin/${branch}`, '--remotes')
  if (own.length) return ask('rev-parse', own.at(-1) + '^')[0]
  if (otherwise === undefined) { console.log('Every commit of this branch is in another pushed branch too, so only what is not committed counts. All since a commit: --base <commit>'); return ask('rev-parse', 'HEAD')[0] }
  // GitHub gives only zeros for a branch that is new, and a commit it no longer has after a forced push.
  try { return ask('rev-parse', '--verify', '--quiet', `${otherwise}^{commit}`)[0] } catch { return ask('rev-parse', 'HEAD^')[0] }
}

function changedFiles (argv) {
  const after = flag => { const i = argv.indexOf(flag); return i < 0 ? null : argv[i + 1] }
  const commit = after('--commit')
  if (commit) return git('diff-tree', '--no-commit-id', '--name-only', '-r', '-m', commit)
  const base = after('--base') ?? ownBase(after('--else') ?? undefined)
  const top = git('rev-parse', '--show-toplevel')[0]
  const fresh = execFileSync('git', ['ls-files', '--others', '--exclude-standard'], { cwd: top, encoding: 'utf8' }).split('\n').filter(Boolean)
  return [...new Set([...git('diff', '--name-only', base), ...fresh])]
}

async function partIds (files) {
  const ids = []
  for (const f of files) {
    const areas = (await import(pathToFileURL(path.join(native, 'tools/test/parts', f + '.mjs')).href)).default
    for (const a of areas ?? []) for (const p of a.parts) if (!p.named) ids.push(p.id)
  }
  return ids
}

async function main (argv) {
  const all = modules(), a = affected(changedFiles(argv), all)
  const p = names => names.flatMap(m => ['-p', all[m].package])
  const profile = argv.includes('--profile') ? ['--profile', argv[argv.indexOf('--profile') + 1]] : []
  // For the workflow's later steps: which modules changed, each between two spaces.
  if (process.env.GITHUB_OUTPUT) fs.appendFileSync(process.env.GITHUB_OUTPUT, `changed= ${a.everything ? 'everything' : a.changed.join(' ')} \n`)
  if (!a.tests.length) { console.log('No module changed: no Rust tests needed.'); if (a.unknown.length) console.log('Not a module, look at it yourself: ' + a.unknown.join(', ')); return 0 }
  const test = a.everything ? ['test', '--no-fail-fast', ...profile, '--workspace'] : ['test', '--no-fail-fast', ...profile, ...p(a.tests)]
  const check = a.check.length ? ['check', ...profile, '--tests', ...p(a.check)] : null
  console.log(`changed  ${a.everything ? 'something every module is built from' : a.changed.join(', ') || 'only files that tests read'}`)
  console.log(`tests    ${a.tests.length} of ${Object.keys(all).length} modules: ${a.tests.join(', ')}`)
  console.log(`check    ${a.check.length} more still have to compile`)
  const ids = a.everything ? [] : await partIds(a.parts)
  console.log(ids.length ? `parts    only if the app behaves differently, and only those that show it:\n         node tools/test/run.mjs --only ${ids.join(',')}` : 'parts    none for this')
  if (a.unknown.length) console.log('Not a module, look at it yourself: ' + a.unknown.join(', '))
  console.log(`\ncargo ${test.join(' ')}${check ? `\ncargo ${check.join(' ')}` : ''}`)
  if (!argv.includes('--run')) return 0
  for (const args of [test, argv.includes('--no-check') ? null : check].filter(Boolean)) {
    const t = Date.now(), r = spawnSync('cargo', args, { cwd: native, stdio: 'inherit' })
    console.log(`cargo ${args[0]}: ${r.status === 0 ? 'fine' : 'FAILED'} in ${Math.round((Date.now() - t) / 1000)} s`)
    if (r.status !== 0) return r.status ?? 1
  }
  return 0
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) process.exitCode = await main(process.argv.slice(2))
