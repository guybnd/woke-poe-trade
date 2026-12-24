// The icon row over the game: what today's app knows of areas, bosses and news, and
// its answers for many cases, for crates/dock. From renderer/:
//   node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/dock/dock.config.mts
import path from 'path'
import { fileURLToPath } from 'url'
import base from '../../../../renderer/vitest.config.mts'

const here = path.dirname(fileURLToPath(import.meta.url))

export default {
  ...base,
  root: path.resolve(here, '../../../../renderer'),
  test: { ...base.test, dir: here, include: ['**/dock-*.golden.ts'], globals: true, testTimeout: 600_000, hookTimeout: 300_000 }
}
