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
// All tests run on GitHub once per release (native-release.yml), never for one feature. A change waits for these and for
// no others: resizing a trade search never tests the screen reader. While you work: tools/check.mjs.
import fs from 'node:fs'
import path from 'node:path'
import { execFileSync, spawnSync } from 'node:child_process'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { remember, same, still, sum } from './passed.mjs'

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

/** For a change that reaches every module, or that nothing here knows: a few modules that use most of the others. */
export const BASICS = ['core', 'net', 'panel', 'price', 'settings', 'ui']
/** The vendored drawing code: what draws most. */
const DRAWING = ['dock', 'pages', 'panel', 'ui', 'window']

/** Folders that say nothing about what is in them. */
const PLAIN = new Set(['renderer', 'public', 'src', 'web', 'woke', 'assets', 'data', 'images', 'testing', 'fixtures', 'http', 'api', 'poe1', 'poe2', 'en', 'ru', 'ko', 'cmn-Hant', 'ja', 'de', 'es', 'fr', 'pt', 'th', 'shared', 'items', 'economy', 'current', 'exchange'])
const PICTURE = /\.(png|webp|jpe?g|svg|gif|ico)$/

/**
 * The modules that name a data file: by its own name, or else by the nearest folder that has a name of its own. The
 * modules that get at it through another one aren't asked: what they show of it is tested with the release.
 */
function named (full, all) {
  const parts = full.split('/'), file = parts.pop(), stem = file.replace(/\.(meta\.)?[a-z0-9]+(\.gz)?$/i, '')
  const bare = x => x.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const who = r => Object.keys(all).filter(m => all[m].files.some(t => r.test(t)))
  const byName = who(new RegExp(`(^|[^\\w-])${bare(file)}\\b`))
  if (byName.length) return byName
  if (stem.length > 4) { const by = who(new RegExp(`["/]${bare(stem)}["/.]`)); if (by.length) return by }
  for (const folder of parts.reverse()) {
    if (PLAIN.has(folder)) continue
    const by = who(new RegExp(`["/]${bare(folder)}["/]`)); if (by.length) return by
  }
  return []
}

/** The same for a picture of the app: by its folder as it is below images, by its file name, by the folders above. Not by a word alone:
    "armour" and "stats" are in most modules, and one small picture had half of them tested, some on Windows. */
function shown (at, all) {
  const parts = at.split('/'), file = parts.pop(), bare = x => x.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const who = r => Object.keys(all).filter(m => all[m].files.some(t => r.test(t)))
  const inside = n => { const folder = parts.slice(0, n).join('/'); return new RegExp(`${PLAIN.has(folder) ? 'images/' : '["/]'}${bare(folder)}/`) }
  const looks = [...(parts.length > 1 ? [inside(parts.length)] : []), new RegExp(`(^|[^\\w-])${bare(file)}\\b`), ...parts.map((_, i) => inside(parts.length - i))]
  for (const r of looks) { const by = who(r); if (by.length) return by }
  return []
}

/** Files outside the modules that tests read. null: not such a file. [] : no module names it, main says so. */
export function readers (full, all) {
  const golden = full.match(/^spike\/native\/goldens\/(?:([^/]+)\/)?/)
  if (golden) {
    const at = golden[1] ?? full.split('/').at(-1).split('.')[0].split('-')[0]
    // "goldens/price/…" as one text, or "price/…" and join("price") in a file that speaks of goldens.
    const whole = new RegExp(`goldens/${at}\\b`), piece = new RegExp(`"/?${at}/|join\\("${at}"\\)|"${at}-(poe|\\{)`)
    return Object.keys(all).filter(m => m === (golden[1] ?? 'core') || all[m].files.some(t => t.includes('goldens') && (whole.test(t) || piece.test(t))))
  }
  if (full.startsWith('spike/native/tests-items/')) return Object.keys(all).filter(m => all[m].files.some(t => t.includes('tests-items')))
  if (/\.md$/.test(full)) return null
  const picture = PICTURE.test(full) && full.match(/^renderer\/public\/images\/(.+)$/)
  if (picture) return shown(picture[1], all)
  return full.startsWith('testing/fixtures/') || full.startsWith('renderer/public/') || /^renderer\/src\/.*\.(json|txt|css)$/.test(full) ? named(full, all) : null
}

/** Outside packages the lock file has in another version now. A new one comes with the module that asks for it. */
export function newVersions (before, after) {
  const read = text => { const m = new Map(); for (const [, n, v] of text.matchAll(/^name = "([^"]+)"\r?\nversion = "([^"]+)"/gm)) m.set(n, (m.get(n) ?? new Set()).add(v)); return m }
  const now = read(after)
  return [...read(before)].filter(([n, vs]) => now.has(n) && [...vs].some(v => !now.get(n).has(v))).map(([n]) => n)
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
    const files = rust(path.join(root, 'crates', name))
    // Files of another module that this one takes in by their path, as "app/src/held.rs": its tests change with them.
    const borrows = [...new Set(files.flatMap(t => [...t.matchAll(/"\/?(?:\.\.\/)+([a-z][a-z-]*\/[^"{]+)/g)].map(m => m[1].replace(/mod\.rs$/, ''))))]
    out[name] = { package: text.match(/^name = "([^"]+)"/m)[1], uses, forTests, files, borrows }
  }
  return out
}

/** `files` as git names them, from the repository's root. `outside`: what newVersions said, if somebody asked it. */
export function affected (files, all, outside) {
  // `felt`: those that others notice. A module's test files are its own business.
  const changed = new Set(), felt = new Set(), reads = new Set(), unknown = []
  // Nothing says which modules feel it: all of them are compiled, and a few are tested.
  let everything = false
  for (const full of files) {
    const by = readers(full, all)
    if (by) { by.forEach(m => reads.add(m)); if (!by.length && !PICTURE.test(full)) { unknown.push(full); BASICS.forEach(m => reads.add(m)) } continue }
    if (!full.startsWith(PREFIX)) continue
    const f = full.slice(PREFIX.length)
    if (f === 'Cargo.lock' && outside && !outside.length) continue
    if (/^Cargo\.(toml|lock)$/.test(f)) { everything = true; BASICS.forEach(m => reads.add(m)); continue }
    if (f.startsWith('vendor/')) { if (!/\.md$/.test(f)) { everything = true; DRAWING.forEach(m => reads.add(m)) } continue }
    const module = f.match(/^crates\/([^/]+)\//)?.[1]
    if (module && all[module]) {
      if (/\.md$/.test(f)) continue
      changed.add(module)
      if (!f.startsWith(`crates/${module}/tests/`)) felt.add(module)
      for (const m in all) if (m !== module && all[m].borrows?.some(b => f.startsWith(`crates/${b}`))) reads.add(m)
      continue
    }
    if (!NOTHING.some(r => r.test(f))) unknown.push(f)
  }
  const tests = new Set([...changed, ...reads])
  for (const m of felt) for (const s of SHOWS[m] ?? []) tests.add(s)
  // Whatever uses a changed module, straight or through another; then those whose tests use any of these.
  const reached = new Set(felt), queue = [...felt]
  while (queue.length) {
    const m = queue.pop()
    for (const [name, x] of Object.entries(all)) if (x.uses.has(m) && !reached.has(name)) { reached.add(name); queue.push(name) }
  }
  for (const [name, x] of Object.entries(all)) if (everything || [...x.forTests].some(d => reached.has(d))) reached.add(name)
  return {
    everything,
    changed: [...changed].sort(),
    tests: [...tests].sort(),
    check: [...reached].filter(m => !tests.has(m)).sort(),
    parts: [...new Set([...felt].flatMap(m => PARTS[m] ?? []))].sort(),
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

export function changedFiles (argv) {
  const after = flag => { const i = argv.indexOf(flag); return i < 0 ? null : argv[i + 1] }
  const commit = after('--commit')
  if (commit) return { files: git('diff-tree', '--no-commit-id', '--name-only', '-r', '-m', commit), base: `${commit}^` }
  const base = after('--base') ?? ownBase(after('--else') ?? undefined)
  const top = git('rev-parse', '--show-toplevel')[0]
  const fresh = execFileSync('git', ['ls-files', '--others', '--exclude-standard'], { cwd: top, encoding: 'utf8' }).split('\n').filter(Boolean)
  return { files: [...new Set([...git('diff', '--name-only', base), ...fresh])], base }
}

async function partIds (files) {
  const ids = []
  for (const f of files) {
    const areas = (await import(pathToFileURL(path.join(native, 'tools/test/parts', f + '.mjs')).href)).default
    for (const a of areas ?? []) for (const p of a.parts) if (!p.named) ids.push(p.id)
  }
  return ids
}

/** Built from Windows' own libraries: on another machine there is nothing of them to test. */
export const ONLY_WINDOWS = ['app', 'web']
export const runsHere = m => process.platform === 'win32' || !ONLY_WINDOWS.includes(m)
/** Those with tests that only run on Windows. */
const ON_WINDOWS = ['app', 'capture', 'install', 'pages', 'pob', 'screen', 'signin', 'web']
/** The modules a change has to have tested on Windows: it reaches one with such tests, or one of its files is for Windows only or has tests for it. */
export function onWindows (files, tests, read = f => { try { return fs.readFileSync(path.join(native, '../..', f), 'utf8') } catch { return '' } }) {
  const own = files.filter(f => f.startsWith(PREFIX + 'crates/') && f.endsWith('.rs') && (/\/win(dows)?(\.rs$|\/)/.test(f) || /^#!\[cfg\(windows\)\]|cfg\(all\(test, windows\)\)|^#\[cfg\(windows\)\]\r?\n(pub(\(crate\))? )?mod \w+ \{/m.test(read(f)))).map(f => f.slice(PREFIX.length).split('/')[1])
  return [...new Set([...tests.filter(m => ON_WINDOWS.includes(m)), ...own])]
}

/**
 * What a change picks, and of that what passed already (`was`: the files as they are now) and nothing since could change.
 * When only others changed something since, by what the release branch got, theirs reaches what it had tested for itself:
 * the rest that is built on it has to compile, as after any change. When this branch changed something, all built on it.
 */
export function picked (argv, all, was) {
  const { files, base } = changedFiles(argv)
  const at = c => execFileSync('git', ['show', `${c}:${PREFIX}Cargo.lock`], { cwd: native, encoding: 'utf8', maxBuffer: 1 << 28 })
  const since = (files, base) => files.includes(PREFIX + 'Cargo.lock') ? newVersions(at(base), argv.includes('--commit') ? at(argv[argv.indexOf('--commit') + 1]) : fs.readFileSync(path.join(native, 'Cargo.lock'), 'utf8')) : undefined
  const outside = since(files, base), a = affected(files, all, outside)
  const done = was ? still(native, (now, tree, onto) => {
    const x = affected(now, all, since(now, tree)), both = now.filter(f => files.includes(f)), theirs = !both.length || same(native, both, [onto, tree], [base, was])
    return x.everything ? null : theirs ? x.tests : [...x.tests, ...x.check]
  }, was, Object.keys(all)) : new Set()
  return { files, a, outside, done, base }
}

async function main (argv) {
  const all = modules(), was = argv.includes('--run') ? sum(native) : null, { a, outside, done } = picked(argv, all, was)
  const p = names => names.flatMap(m => ['-p', all[m].package])
  const profile = argv.includes('--profile') ? ['--profile', argv[argv.indexOf('--profile') + 1]] : []
  // For the workflow's later steps: which modules changed, each between two spaces.
  if (process.env.GITHUB_OUTPUT) fs.appendFileSync(process.env.GITHUB_OUTPUT, `changed= ${a.everything ? 'everything' : a.changed.join(' ')} \n`)
  if (!a.tests.length) { console.log('No module changed: no Rust tests needed.'); if (a.unknown.length) console.log('Not a module, look at it yourself: ' + a.unknown.join(', ')); return 0 }
  const left = a.tests.filter(m => !done.has(m) && runsHere(m)), test = left.length ? ['test', '--tests', ...profile, ...p(left)] : null
  const check = a.check.length ? ['check', ...profile, '--tests', ...p(a.check)] : null
  console.log(`changed  ${[a.everything ? `something every module is built from${outside?.length ? ` (${outside.join(', ')})` : ''}` : '', a.changed.join(', ')].filter(Boolean).join(', ') || 'only files that tests read'}`)
  console.log(`tests    ${a.tests.length} of ${Object.keys(all).length} modules: ${a.tests.join(', ')}${left.length < a.tests.length ? `; passed already: ${a.tests.filter(m => done.has(m)).join(', ')}` : ''}`)
  if (!a.tests.every(runsHere)) console.log(`         not here: ${a.tests.filter(m => !runsHere(m)).join(', ')}, whose tests need Windows`)
  console.log(`check    ${a.check.length} more still have to compile`)
  const ids = await partIds(a.parts)
  console.log(ids.length ? `parts    only if the app behaves differently, and only those that show it:\n         node tools/test/run.mjs --only ${ids.join(',')}` : 'parts    none for this')
  if (a.unknown.length) console.log('Not a module, look at it yourself: ' + a.unknown.join(', '))
  console.log(['', ...[test, check].filter(Boolean).map(c => `cargo ${c.join(' ')}`)].join('\n'))
  if (!argv.includes('--run')) return 0
  for (const args of [test, argv.includes('--no-check') ? null : check].filter(Boolean)) {
    const t = Date.now(), r = spawnSync('cargo', args, { cwd: native, stdio: 'inherit' })
    console.log(`cargo ${args[0]}: ${r.status === 0 ? 'fine' : 'FAILED'} in ${Math.round((Date.now() - t) / 1000)} s`)
    if (r.status !== 0) return r.status ?? 1
  }
  // join.mjs doesn't test these very files again. Only for all of this branch's work.
  if (!argv.some(a => ['--base', '--commit', '--else', '--no-check'].includes(a))) remember(native, was)
  return 0
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) process.exitCode = await main(process.argv.slice(2))
