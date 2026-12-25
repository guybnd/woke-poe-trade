// The builds window's answers for crates/builds and crates/pob. From renderer/:
//   node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/builds/builds.config.mts
import path from 'path'
import { fileURLToPath } from 'url'
import base from '../../../../renderer/vitest.config.mts'

const here = path.dirname(fileURLToPath(import.meta.url))
const root = path.resolve(here, '../../../..')

export default {
  ...base,
  root: path.join(root, 'renderer'),
  resolve: { ...base.resolve, alias: { ...(base.resolve?.alias as object), electron: path.join(root, 'testing/fake-host/stubs/electron.ts') } },
  test: { ...base.test, dir: here, include: ['**/*.golden.ts'], globals: true, testTimeout: 1_800_000, hookTimeout: 300_000 }
}
