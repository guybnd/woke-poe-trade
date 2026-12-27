// What today's main process does, for crates/desktop. From testing/:
//   node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/desktop/desktop.config.mts
import path from 'path'
import { fileURLToPath } from 'url'

const here = path.dirname(fileURLToPath(import.meta.url))
const testing = path.resolve(here, '../../../../testing')

export default {
  root: testing,
  resolve: { alias: { electron: path.join(testing, 'fake-host/stubs/electron.ts') } },
  test: { dir: here, include: ['**/*.golden.ts'], globals: true, testTimeout: 300_000 }
}
