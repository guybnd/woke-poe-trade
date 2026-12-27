// Saves today's Path of Building answers for the Rust tests (crates/pob). See README.md.
// With WOKE_CAPTURE=<file>, runs the renderer's own build tests instead and
// records every build and item text they read.
import path from 'path'
import { fileURLToPath } from 'url'
import base from '../../../../renderer/vitest.config.mts'

const here = path.dirname(fileURLToPath(import.meta.url))
const root = path.resolve(here, '../../../..')
const capture = process.env.WOKE_CAPTURE
const heads: Array<[string, string, string]> = [
  ['/main/src/woke/pob-parse.ts', 'export function parseBuild (xml: string): PobDetails {', "['build', xml]"],
  ['/ipc/pob-item.ts', 'export function parseItemText (text: string, ranges?: Map<number, number>): PobItem {', "['item', text, ranges ? [...ranges] : null]"]
]
const recorder = {
  name: 'woke-capture-builds',
  enforce: 'pre' as const,
  transform (code: string, id: string) {
    const h = heads.find(([f]) => id.split('?')[0].replace(/\\/g, '/').endsWith(f))
    if (!h) return
    if (!code.includes(h[1])) throw new Error(`${h[0]} moved: fix the recorder`)
    return { code: `import { appendFileSync as __append } from 'fs'\n${code.replace(h[1], `${h[1]}\n  __append(${JSON.stringify(capture)}, JSON.stringify(${h[2]}) + '\\n')`)}`, map: null }
  }
}

export default {
  ...base,
  root: path.join(root, 'renderer'),
  resolve: { ...base.resolve, alias: { ...(base.resolve?.alias as object), electron: path.join(root, 'testing/fake-host/stubs/electron.ts') } },
  plugins: [...base.plugins!, ...(capture ? [recorder] : [])],
  test: {
    ...base.test,
    ...(capture ? { include: ['test/woke/**/*.test.ts'] } : { dir: here, include: [process.env.WOKE_TIME ? '**/*.time.ts' : '**/*.golden.ts'] }),
    testTimeout: 600_000,
    hookTimeout: 600_000
  }
}
