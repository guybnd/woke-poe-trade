// What a pull request needs to test, from the files it changes (one per line
// on stdin): the overlay specs (testing/e2e/scope.json) and the renderer files
// whose unit tests to run (vitest related). "all" when a change reaches
// shared code. Master runs everything and never asks this.
//   git diff --name-only origin/master... | node testing/tools/ci-scope.mjs [--base master-scope.json]
// prints {"e2e": "all" | ["a.spec.ts", ...], "unit": "all" | ["src/x.ts", ...]}
// with unit paths relative to renderer/, as vitest there takes them.
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'

const SCOPE = JSON.parse(fs.readFileSync(fileURLToPath(new URL('../e2e/scope.json', import.meta.url)), 'utf8'))

// Unit tests that read source files instead of importing them (font sizes,
// panel tags, the dock order, the README's module table): vitest related can't
// trace them, so a pull request that changes renderer code always runs them.
export const SCANS = [
  'test/woke/app-icon.test.ts', 'test/woke/cluster-graph.test.ts', 'test/woke/dock-order.test.ts',
  'test/woke/filter-tag-words.test.ts', 'test/woke/help-format.test.ts', 'test/woke/live-data.test.ts', 'test/woke/panel-drag.test.ts',
  'test/woke/panel-opacity.test.ts', 'test/woke/readme.test.ts', 'test/woke/text-scale.test.ts'
]

// Changes no test can see (docs, .gitignore files, how long each spec takes,
// our machines' own scripts, workflows other than the tests and the release).
// README.md and docs/tools.md are read by readme.test.ts.
const README = ['README.md', 'docs/tools.md']
// The native app has tests of its own (native-tests.yml). Only these parts of
// it are read by the tests here; test.yml has the same list.
const NATIVE_READ = 'crates/pages/src/[^/]+\\.js$|crates/settings/data/|tools/test/|goldens/loot/build-'
const IGNORED = [/^docs\/(?!tools\.md$)/, /^(?!(README|docs\/tools)\.md$).*\.md$/, /^testing\/fixtures\/screens\/frames\//, /^testing\/e2e\/landing-/, /(^|\/)\.gitignore$/,
  /^testing\/e2e\/times\.json$/, /^scripts\/(woke-check|woke-dev|pc-runner)\./, /^scripts\/(devbox|windows)-runner\//,
  /^\.github\/workflows\/(?!(test|release)\.yml$)/, new RegExp(`^spike/native/(?!${NATIVE_READ})`)]

// Fixtures only the unit tests read (ci-scope.test.ts checks that nothing in
// testing/ names them): every unit test, no overlay test.
export const UNIT_FIXTURES = [
  'testing/fixtures/drops/rare-stages.json', 'testing/fixtures/ninja-mod-keyed/', 'testing/fixtures/ninja-picks-price/',
  'testing/fixtures/poe1-parity/', 'testing/fixtures/poe2-parity/', 'testing/fixtures/poe2-data-shapes.json',
  'testing/fixtures/trade-queries.json', 'testing/fixtures/unique-mod-lines/'
]
const under = (f, paths) => paths.some(p => p.endsWith('/') ? f.startsWith(p) : f === p)

export function scope (files, scopeDoc = SCOPE, baseDoc = null) {
  files = files.map(f => f.trim().replace(/\\/g, '/')).filter(f => f && !IGNORED.some(r => r.test(f)))
  return { e2e: e2eScope(files, scopeDoc, baseDoc), unit: unitScope(files) }
}

// PoE 2-only code and data: a poe2 folder anywhere in the path, or a file
// named poe2-*, build-poe2-* or refresh-poe2-*. When the spec map doesn't
// list such a file, it runs the PoE 2 specs (every spec with poe2 in its
// name) instead of everything. The smoke set still starts the app.
export function isPoe2Path (f) {
  const segs = f.split('/')
  const file = segs.pop()
  return segs.some(s => /^poe2([-.]|$)/.test(s)) || /^((build|refresh)-)?poe2[-.]/.test(file)
}

function e2eScope (files, doc, baseDoc) {
  const picked = new Set()
  for (const f of files) {
    // Unit tests and main's own tests (run with the OCR job in full) touch nothing the overlay runs.
    if (/^renderer\/test\/|^testing\/main\/|^testing\/vision\//.test(f) || README.includes(f) || under(f, UNIT_FIXTURES)) continue
    const spec = /^testing\/e2e\/([^/]+\.spec\.ts)$/.exec(f)
    if (spec) { picked.add(spec[1]); continue }
    // The spec map itself: the specs whose paths changed against master's
    // copy (the base). Without the base, everything.
    if (f === 'testing/e2e/scope.json') {
      if (!baseDoc?.specs) return 'all'
      for (const [s, paths] of Object.entries(doc.specs)) {
        if (JSON.stringify(paths) !== JSON.stringify(baseDoc.specs[s])) picked.add(s)
      }
      // A changed smoke set: its specs run (they're added below once anything is picked).
      if (JSON.stringify(doc.smoke) !== JSON.stringify(baseDoc.smoke)) for (const s of doc.smoke) picked.add(s)
      continue
    }
    const specs = Object.entries(doc.specs).filter(([, paths]) => under(f, paths))
    if (!specs.length && isPoe2Path(f)) {
      for (const s of Object.keys(doc.specs)) if (/poe2/.test(s)) picked.add(s)
      continue
    }
    if (!specs.length) return 'all'
    for (const [s] of specs) picked.add(s)
  }
  if (!picked.size) return []
  for (const s of doc.smoke) picked.add(s)
  return [...picked].sort()
}

function unitScope (files) {
  const related = new Set()
  for (const f of files) {
    if (/^testing\/(main|vision|e2e|tools|fake-host|perf|electron)\//.test(f)) continue
    if (README.includes(f)) { related.add('test/woke/readme.test.ts'); continue }
    if (/^(renderer\/src|main\/src|ipc)\//.test(f) || /^renderer\/test\/.*\.test\.ts$/.test(f)) {
      related.add(path.posix.relative('renderer', f))
      continue
    }
    // Test helpers and setup, data, config, packages: everything.
    return 'all'
  }
  if ([...related].some(f => !f.startsWith('test/'))) SCANS.forEach(f => related.add(f))
  return [...related].sort()
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const input = fs.readFileSync(0, 'utf8')
  // --base <file>: master's scope.json, so a change to the map runs only the
  // specs it touched. A missing or broken copy just runs everything for it.
  const at = process.argv.indexOf('--base')
  let base = null
  if (at > 1) try { base = JSON.parse(fs.readFileSync(process.argv[at + 1], 'utf8')) } catch {}
  console.log(JSON.stringify(scope(input.split('\n'), SCOPE, base)))
}
