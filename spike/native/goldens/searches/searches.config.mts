// Today's saved trade searches: folders, sorts, links, pictures and the ready-made folder, for
// crates/searches. From renderer/:
//   node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/searches/searches.config.mts
import path from 'path'
import { fileURLToPath } from 'url'
import base from '../../../../renderer/vitest.config.mts'

const here = path.dirname(fileURLToPath(import.meta.url))

export default {
  ...base,
  root: path.resolve(here, '../../../../renderer'),
  test: { ...base.test, dir: here, include: ['**/*.golden.ts'], globals: true, testTimeout: 600_000, hookTimeout: 300_000 }
}
