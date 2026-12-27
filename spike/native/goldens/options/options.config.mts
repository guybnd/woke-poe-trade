// Settings' pages, names and lists as today's app has them, for crates/settings-window,
// and what every control on them changes. From renderer/:
//   node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/options/options.config.mts
import path from 'path'
import { fileURLToPath } from 'url'
import base from '../../../../renderer/vitest.config.mts'

const here = path.dirname(fileURLToPath(import.meta.url))

export default {
  ...base,
  root: path.resolve(here, '../../../../renderer'),
  test: { ...base.test, dir: here, include: ['**/options-*.golden.ts'], testTransformMode: { web: ['**/*.golden.ts'] }, globals: true, testTimeout: 600_000, hookTimeout: 300_000 }
}
