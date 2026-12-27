// What today's saved lists do with folders, picks, drags and keys, for
// crates/tree. From renderer/:
//   node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/tree/tree.config.mts
import path from 'path'
import { fileURLToPath } from 'url'
import base from '../../../../renderer/vitest.config.mts'

const here = path.dirname(fileURLToPath(import.meta.url))

export default {
  ...base,
  root: path.resolve(here, '../../../../renderer'),
  test: { ...base.test, dir: here, include: ['**/*.golden.ts'], globals: true, testTimeout: 600_000, hookTimeout: 300_000 }
}
