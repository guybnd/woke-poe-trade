// Today's default settings, its list of tools and the hotkeys it registers for
// many settings, for crates/settings. From renderer/:
//   node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/settings/settings.config.mts
import path from 'path'
import { fileURLToPath } from 'url'
import base from '../../../../renderer/vitest.config.mts'

const here = path.dirname(fileURLToPath(import.meta.url))

export default {
  ...base,
  root: path.resolve(here, '../../../../renderer'),
  test: { ...base.test, dir: here, include: ['**/settings-*.golden.ts'], globals: true, testTimeout: 600_000, hookTimeout: 300_000 }
}
