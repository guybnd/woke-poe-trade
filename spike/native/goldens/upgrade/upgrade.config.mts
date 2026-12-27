// What today's Config.ts makes of old and damaged settings, for
// crates/settings (upgrade.rs) and crates/setup. From renderer/:
//   node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/upgrade/upgrade.config.mts
import path from 'path'
import { fileURLToPath } from 'url'
import base from '../../../../renderer/vitest.config.mts'

const here = path.dirname(fileURLToPath(import.meta.url))

export default {
  ...base,
  root: path.resolve(here, '../../../../renderer'),
  test: { ...base.test, dir: here, include: ['**/upgrade-*.golden.ts'], globals: true, testTimeout: 1_200_000, hookTimeout: 300_000 }
}
