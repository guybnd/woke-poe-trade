// What a pull request tests (testing/tools/ci-scope.mjs, testing/e2e/scope.json).
import { execFileSync } from 'child_process'
import fs from 'fs'
import path from 'path'
import { describe, it, expect } from 'vitest'
// @ts-expect-error plain JS module
import { scope, SCANS, UNIT_FIXTURES } from '../tools/ci-scope.mjs'
// @ts-expect-error plain JS module
import { appReads, APP_FILES } from '../../docs/scripts/app-reads.mjs'

const ROOT = path.resolve(__dirname, '../..')
const DOC = JSON.parse(fs.readFileSync(path.join(ROOT, 'testing/e2e/scope.json'), 'utf8')) as { smoke: string[], specs: Record<string, string[]> }
const SPECS = fs.readdirSync(path.join(ROOT, 'testing/e2e')).filter(f => f.endsWith('.spec.ts')).sort()

describe('the spec map', () => {
  it('lists every spec, and only specs that exist', () => {
    expect(Object.keys(DOC.specs).sort()).toEqual(SPECS)
    for (const s of DOC.smoke) expect(SPECS).toContain(s)
  })

  it('has every spec that copies items list the parser and price check', () => {
    const copies = /Ctrl \+ D|Alt \+ D|Alt \+ M|Alt \+ F'|'Alt \+ F|items\/|hoverItem|priceCheck\(/
    const missing = SPECS.filter(s => !s.startsWith('landing-'))
      .filter(s => copies.test(fs.readFileSync(path.join(ROOT, 'testing/e2e', s), 'utf8')))
      .filter(s => !DOC.specs[s].includes('renderer/src/parser/'))
    expect(missing).toEqual([])
  })

  it('names unit tests that read source files, and they exist', () => {
    for (const f of SCANS as string[]) expect(fs.existsSync(path.join(ROOT, 'renderer', f))).toBe(true)
  })

  it('calls a fixture unit-only when nothing in testing/ names it', () => {
    // Git's own list: builds and reports in testing/ quote the app's data.
    const code = execFileSync('git', ['ls-files', 'testing'], { cwd: ROOT, encoding: 'utf8' }).split('\n')
      .filter(f => /\.(ts|mjs|js|json)$/.test(f) && !/^testing\/(fixtures\/|tools\/ci-scope\.mjs$|main\/ci-scope\.test\.ts$)/.test(f))
      .map(f => path.join(ROOT, f)).filter(f => fs.existsSync(f)).map(f => fs.readFileSync(f, 'utf8'))
    expect(code.length).toBeGreaterThan(200)
    for (const f of UNIT_FIXTURES as string[]) {
      expect(fs.existsSync(path.join(ROOT, f)), f).toBe(true)
      expect(code.some(c => c.includes(path.posix.basename(f))), f).toBe(false)
    }
  })

  it('names paths that exist', () => {
    const missing = Object.values(DOC.specs).flat().filter(p => !fs.existsSync(path.join(ROOT, p)))
    expect([...new Set(missing)]).toEqual([])
  })
})

describe('a pull request', () => {
  it('changing one module runs its specs and the smoke set', () => {
    const r = scope(['renderer/src/web/woke/wickerman/WickermanDock.vue'])
    expect(r.e2e).toEqual(['in-game.spec.ts', 'search-price-check.spec.ts', 'toolkit.spec.ts', 'viscera-versions.spec.ts', 'wickerman-dock.spec.ts', 'wickerman-window.spec.ts'])
    expect(r.unit).toEqual(['src/web/woke/wickerman/WickermanDock.vue', ...SCANS].sort())
  })

  it('changing shared code runs every spec', () => {
    expect(scope(['renderer/src/web/woke/ui/WButton.vue']).e2e).toBe('all')
    expect(scope(['main/src/woke/index.ts']).e2e).toBe('all')
    expect(scope(['testing/e2e/harness.ts']).e2e).toBe('all')
    expect(scope(['.github/workflows/test.yml'])).toEqual({ e2e: 'all', unit: 'all' })
  })

  it('a spec it changes runs, with the smoke set', () => {
    expect(scope(['testing/e2e/trade.spec.ts']).e2e).toEqual(['in-game.spec.ts', 'toolkit.spec.ts', 'trade.spec.ts'])
  })

  it('unit tests alone run themselves and no overlay tests', () => {
    expect(scope(['renderer/test/woke/wickerman.test.ts'])).toEqual({ e2e: [], unit: ['test/woke/wickerman.test.ts'] })
  })

  it('test helpers, data or packages run every unit test', () => {
    expect(scope(['renderer/test/helpers/game-data.ts']).unit).toBe('all')
    expect(scope(['renderer/public/data/en/items.ndjson']).unit).toBe('all')
    expect(scope(['renderer/package-lock.json']).unit).toBe('all')
  })

  it('docs alone run nothing; the README runs the test of its module table', () => {
    expect(scope(['docs/index.md', 'CHANGELOG.md', 'renderer/.gitignore'])).toEqual({ e2e: [], unit: [] })
    expect(scope(['README.md'])).toEqual({ e2e: [], unit: ['test/woke/readme.test.ts'] })
    expect(scope(['docs/tools.md'])).toEqual({ e2e: [], unit: ['test/woke/readme.test.ts'] })
  })

  it('files no overlay test can see run none', () => {
    expect(scope(['testing/e2e/times.json', 'scripts/woke-check.ps1', 'scripts/devbox-runner/net.sh', '.github/workflows/pages.yml'])).toEqual({ e2e: [], unit: [] })
    expect(scope(['testing/fixtures/drops/rare-stages.json'])).toEqual({ e2e: [], unit: 'all' })
    expect(scope(['testing/fixtures/poe2-parity/parse.json'])).toEqual({ e2e: [], unit: 'all' })
    // Their neighbours still run everything.
    expect(scope(['testing/fixtures/drops/poe1-drops.json']).e2e).toBe('all')
    expect(scope(['.github/workflows/release.yml']).e2e).toBe('all')
    expect(scope(['.github/actions/fake-game-setup/action.yml']).e2e).toBe('all')
    expect(scope(['scripts/game-data/source.mjs'])).toEqual({ e2e: 'all', unit: 'all' })
    // No unit test imports the fake game; the map says which overlay tests it runs.
    expect(scope(['testing/fake-host/game.ts']).unit).toEqual([])
  })

  it('a parser change runs the specs that copy items', () => {
    const r = scope(['renderer/src/parser/Parser.ts'])
    for (const s of ['loot-filter-weights.spec.ts', 'sessions-deaths.spec.ts', 'map-mods-tabs.spec.ts', 'text-size.spec.ts']) expect(r.e2e).toContain(s)
  })

  it('PoE 2-only files the map does not list run the PoE 2 specs, not everything', () => {
    const poe2 = SPECS.filter(s => s.includes('poe2'))
    for (const f of ['renderer/public/data/poe2/expedition-mods.json', 'renderer/scripts/build-poe2-expedition-mods.mjs', 'testing/fixtures/poe2/LogbookOcean.txt']) {
      const r = scope([f]).e2e as string[]
      expect(r).toEqual([...new Set([...poe2, ...DOC.smoke])].sort())
    }
    // A PoE 2 file in a folder the map lists keeps that folder's specs.
    expect(scope(['renderer/src/web/price-check/trade/poe2-trade.ts']).e2e).toContain('price-check.spec.ts')
    // Shared code next to PoE 2 code still runs everything.
    expect(scope(['renderer/src/web/woke/ui/small-unit.ts', 'renderer/public/data/poe2/trials.json']).e2e).toBe('all')
    expect(scope(['renderer/src/web/woke/poe2ish.ts']).e2e).toBe('all')
  })

  it('a change to the spec map runs the specs it touched, given master\'s copy', () => {
    const base = JSON.parse(JSON.stringify(DOC))
    delete base.specs['poe2-search-trials.spec.ts']
    base.specs['trade.spec.ts'] = ['renderer/src/web/woke/trade/old.ts']
    expect(scope(['testing/e2e/scope.json'], DOC, base).e2e).toEqual(['in-game.spec.ts', 'poe2-search-trials.spec.ts', 'toolkit.spec.ts', 'trade.spec.ts'])
    expect(scope(['testing/e2e/scope.json'], DOC, DOC).e2e).toEqual([])
    expect(scope(['testing/e2e/scope.json'], DOC, { ...DOC, smoke: ['toolkit.spec.ts'] }).e2e).toEqual(['in-game.spec.ts', 'toolkit.spec.ts'])
    expect(scope(['testing/e2e/scope.json']).e2e).toBe('all')
  })

  it('price check code runs the price check specs', () => {
    const r = scope(['renderer/src/web/price-check/filters/create-stat-filters.ts'])
    expect(r.e2e).toContain('price-check.spec.ts')
    expect(r.e2e).toContain('price-stat-columns.spec.ts')
    expect(r.e2e).not.toContain('wickerman-dock.spec.ts')
  })
})

describe('the native app', () => {
  // Its own tests are native-tests.yml's. The page's tests read a few of its files.
  const READ = ['spike/native/crates/pages/src/holds.js', 'spike/native/crates/settings/data/poe1.json', 'spike/native/tools/test/titles.json', 'spike/native/goldens/loot/build-poe1.json.gz']
  const OWN = ['spike/native/crates/panel/src/lib.rs', 'spike/native/Cargo.lock', 'spike/native/crates/pages/src/lib.rs', 'spike/native/goldens/loot/screens.json']

  it('runs none of these tests for its own code, and all for what they read', () => {
    expect(scope(OWN, DOC)).toEqual({ e2e: [], unit: [] })
    for (const f of READ) expect(scope([f], DOC), f).toEqual({ e2e: 'all', unit: 'all' })
  })

  it('has the same list in test.yml', () => {
    const yml = fs.readFileSync(path.join(ROOT, '.github/workflows/test.yml'), 'utf8').split('\n')
    const at = yml.findIndex(l => l.trim().startsWith('spike/native/crates/pages/src/*.js|'))
    expect(yml[at + 1].trim()).toBe('spike/native/*) ;;')
    const list = yml[at].trim().split(')')[0].split('|').map(p => new RegExp('^' + p.replace(/\./g, '\\.').replace(/\*/g, '.*') + '$'))
    for (const f of READ) expect(list.some(p => p.test(f)), f).toBe(true)
    for (const f of OWN) expect(list.some(p => p.test(f)), f).toBe(false)
  })
})

describe('the website check', () => {
  // test.yml runs it for docs/ and the few app files the site reads.
  it('runs for every app file the website reads', () => {
    expect(appReads()).toEqual([...APP_FILES].sort())
    const site = fs.readFileSync(path.join(ROOT, '.github/workflows/test.yml'), 'utf8').split('\n').filter(l => /\bsite=true\b.*;;/.test(l))
      .flatMap(l => l.trim().split(')')[0].split('|'))
    for (const f of APP_FILES as string[]) expect(site.some(p => p.endsWith('*') ? f.startsWith(p.slice(0, -1)) : f === p), f).toBe(true)
  })
})
