// Runs today's TypeScript price check on every item text of the parser goldens
// and saves its presets, request bodies and row actions for the Rust tests.
// From renderer/:
//   node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/price/price.config.mts
import path from 'path'
import { fileURLToPath } from 'url'
import base from '../../../../renderer/vitest.config.mts'

const here = path.dirname(fileURLToPath(import.meta.url))

export default {
  ...base,
  root: path.resolve(here, '../../../../renderer'),
  resolve: {
    alias: [
      { find: /^@\/web\/i18n$/, replacement: path.join(here, 'i18n.ts') },
      ...Object.entries(base.resolve!.alias as Record<string, string>).map(([find, replacement]) => ({ find, replacement }))
    ]
  },
  test: {
    ...base.test,
    dir: here,
    include: ['**/price-*.golden.ts'],
    // Screens as the app builds them, not for server rendering.
    testTransformMode: { web: ['**/price-*.golden.ts'] },
    globals: true,
    testTimeout: 3_600_000,
    hookTimeout: 300_000
  }
}
