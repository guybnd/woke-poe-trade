// Runs today's loot filter generator and saves its answers for the Rust tests
// (crates/loot). Reuses the renderer's aliases, plugins and test setup. From renderer/:
//   node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/loot/loot.config.mts [name]
import path from 'path'
import { fileURLToPath } from 'url'
import base from '../../../../renderer/vitest.config.mts'

const here = path.dirname(fileURLToPath(import.meta.url))
const renderer = path.resolve(here, '../../../../renderer')

// The tables behind the rules are module constants, most of them not exported.
// `__consts('a', 'B')` in a golden reads them through this extra export.
const consts = {
  name: 'woke-loot-consts',
  enforce: 'pre' as const,
  transform (code: string, id: string) {
    const file = id.split('?')[0].replace(/\\/g, '/')
    // The drops the PoE 2 corpus test makes, which it keeps to itself.
    if (file.endsWith('/test/woke/poe2-strictness-corpus.test.ts')) return { code: `${code}\nexport { corpus2 }\n`, map: null }
    if (!/\/src\/web\/woke\/.*\.ts$/.test(file)) return
    const names = [...code.matchAll(/^(?:export )?(?:const|let) ([A-Za-z_$][\w$]*)\b/gm)].map(m => m[1])
    const fns = [...code.matchAll(/^(?:export )?function ([A-Za-z_$][\w$]*)\b/gm)].map(m => m[1])
    return { code: `${code}\nexport const __consts = (n) => { switch (n) { ${[...new Set([...names, ...fns])].map(n => `case '${n}': return ${n}`).join('\n')} } }\n`, map: null }
  }
}

export default {
  ...base,
  root: renderer,
  plugins: [...base.plugins!, consts],
  test: {
    ...base.test,
    dir: here,
    include: ['**/*.golden.ts'],
    globals: true,
    testTimeout: 1_800_000,
    hookTimeout: 600_000
  }
}
