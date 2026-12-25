// The campaign guide, the run timer, a run's timeline and the lab, for
// crates/campaign. From renderer/:
//   node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/campaign/campaign.config.mts
import path from 'path'
import { fileURLToPath } from 'url'
import base from '../../../../renderer/vitest.config.mts'

const here = path.dirname(fileURLToPath(import.meta.url))

export default {
  ...base,
  root: path.resolve(here, '../../../../renderer'),
  test: { ...base.test, dir: here, include: ['**/*.golden.ts'], globals: true, testTimeout: 1_800_000, hookTimeout: 300_000 }
}
