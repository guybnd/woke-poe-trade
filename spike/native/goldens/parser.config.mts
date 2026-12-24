// Runs today's TypeScript parser and saves its answers for the Rust tests.
// Reuses the renderer's aliases, plugins and test setup. From renderer/:
//   node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/parser.config.mts
// With WOKE_CAPTURE=<file>, runs the renderer's own tests instead and records
// every item text they parse (see README.md).
import path from 'path'
import { fileURLToPath } from 'url'
import base from '../../../renderer/vitest.config.mts'

const here = path.dirname(fileURLToPath(import.meta.url))
const renderer = path.resolve(here, '../../../renderer')
const capture = process.env.WOKE_CAPTURE

const recorder = {
  name: 'woke-capture-items',
  enforce: 'pre' as const,
  transform (code: string, id: string) {
    if (!id.split('?')[0].replace(/\\/g, '/').endsWith('/src/parser/Parser.ts')) return
    const head = 'export function parseClipboard (clipboard: string): Result<ParsedItem, string> {'
    if (!code.includes(head)) throw new Error('parseClipboard moved: fix the recorder')
    return {
      code: `import { appendFileSync as __append } from 'fs'\n${code.replace(head, `${head}\n  __append(${JSON.stringify(capture)}, JSON.stringify([gameReader ? 'poe2' : 'poe1', clipboard]) + '\\n')`)}`,
      map: null
    }
  }
}

export default {
  ...base,
  root: renderer,
  plugins: [...base.plugins!, ...(capture ? [recorder] : [])],
  test: {
    ...base.test,
    ...(capture ? {} : { dir: here, include: ['**/parser-*.golden.ts', '**/pasted-*.golden.ts'] }),
    globals: true,
    testTimeout: 300_000,
    hookTimeout: 300_000
  }
}
